//! Deterministic disjoint-interior subtraction with bounded fragment growth.
use super::*;
#[derive(Debug)]
pub enum Split {
    Inside(Brush),
    Outside,
    Both { inside: Brush, outside: Brush },
}
fn split(b: &Brush, f: &Face) -> Result<Split, String> {
    let corners = b.corners()?;
    let values: Vec<_> = corners.iter().map(|p| dot(f.n, p.point) - f.d).collect();
    if values.iter().all(|x| *x <= 1e-9) {
        return Ok(Split::Inside(b.clone()));
    }
    if values.iter().all(|x| *x >= -1e-9) {
        return Ok(Split::Outside);
    }
    let mut opposite = f.clone();
    opposite.n = mul(f.n, -1.);
    opposite.d = -f.d;
    Ok(Split::Both {
        inside: b.clip(f.clone())?,
        outside: b.clip(opposite)?,
    })
}
pub fn subtract(target: &Brush, cutter: &Brush, material: &str) -> Result<Vec<Brush>, String> {
    if !cutter.topology.is_empty() {
        return Err("Cut requires a convex cutter profile".into());
    }
    let (a, b) = target.bounds()?;
    let (c, d) = cutter.bounds()?;
    if (0..3).any(|i| b[i] <= c[i] + 1e-9 || d[i] <= a[i] + 1e-9) {
        return Ok(vec![target.clone()]);
    }
    let mut inside = target.clone();
    let mut pieces = vec![];
    for f in &cutter.faces {
        let mut plane = f.clone();
        plane.material = material.into();
        plane.mapping = Mapping::default();
        match split(&inside, &plane)? {
            Split::Inside(b) => inside = b,
            Split::Outside => {
                return Ok(vec![target.clone()]);
            }
            Split::Both { inside: b, outside } => {
                pieces.push(outside);
                inside = b;
            }
        }
    }
    Ok(pieces)
}
impl Document {
    pub fn cut(
        &self,
        targets: &[u64],
        cutter: &Brush,
        material: &str,
    ) -> Result<(Self, Vec<u64>), String> {
        let estimated_work: usize = self
            .brushes
            .iter()
            .filter(|b| targets.contains(&b.id))
            .map(|b| {
                let planes = b.faces.len() + cutter.faces.len();
                planes.pow(4)
            })
            .sum();
        if estimated_work > 8_000_000 {
            return Err("Cut exceeds bounded preview workload; select fewer targets or simplify the profile".into());
        }
        if targets.is_empty() {
            return Err("Select explicit Cut targets first".into());
        }
        cutter.polygons()?;
        let unique: std::collections::BTreeSet<_> = targets.iter().copied().collect();
        if unique.len() != targets.len()
            || unique
                .iter()
                .any(|id| !self.brushes.iter().any(|b| b.id == *id))
        {
            return Err("Duplicate or missing Cut target".into());
        }
        let mut fragments = std::collections::BTreeMap::new();
        let mut final_count = self.brushes.len() - targets.len();
        for b in self.brushes.iter().filter(|b| unique.contains(&b.id)) {
            let pieces = subtract(b, cutter, material)?;
            final_count += pieces.len();
            fragments.insert(b.id, pieces);
        }
        if final_count > MAX_BRUSHES {
            return Err("Cut exceeds aggregate brush limit".into());
        }
        let mut candidate = self.clone();
        candidate.brushes.clear();
        let mut selected = vec![];
        let mut provenance = std::collections::BTreeMap::new();
        for source in &self.brushes {
            if let Some(pieces) = fragments.remove(&source.id) {
                let mut replacements = vec![];
                for (i, mut b) in pieces.into_iter().enumerate() {
                    // Unchanged legacy targets are allowed; new off-grid fragments are not.
                    if b != *source {
                        self.grid.brush(&b)?;
                    }
                    b.id = if i == 0 {
                        source.id
                    } else {
                        let id = candidate.next_id;
                        candidate.next_id = id.checked_add(1).ok_or("Brush identity exhausted")?;
                        id
                    };
                    replacements.push(b.id);
                    candidate.brushes.push(b);
                }
                selected.extend(&replacements);
                provenance.insert(source.id, replacements);
            } else {
                candidate.brushes.push(source.clone());
            }
        }
        for g in &mut candidate.groups {
            g.members = g
                .members
                .iter()
                .flat_map(|id| provenance.get(id).cloned().unwrap_or_else(|| vec![*id]))
                .collect();
        }
        candidate.clean_groups();
        candidate.accept_from(self)?;
        Ok((candidate, selected))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn volume(b: &Brush) -> f64 {
        b.polygons()
            .unwrap()
            .iter()
            .map(|p| {
                let o = p.points[0];
                (1..p.points.len() - 1)
                    .map(|i| dot(o, cross(p.points[i], p.points[i + 1])) / 6.)
                    .sum::<f64>()
            })
            .sum()
    }
    #[test]
    fn brush_cut_window_recess_full_tangent_and_groups() {
        let mut d = Document::empty();
        let id = d.insert(Brush::cuboid(0, [0.; 3], [4., 3., 0.5], "wall"));
        d.group("wall", vec![id]).unwrap();
        let cutter = Brush::cuboid(0, [1., 1., -1.], [2., 2., 1.], "cut");
        let (q, ids) = d.cut(&[id], &cutter, "cut").unwrap();
        assert_eq!(ids.len(), 4);
        assert_eq!(q.groups[0].members, ids);
        assert!((q.brushes.iter().map(volume).sum::<f64>() - 5.5).abs() < 1e-7);
        q.validate_authoring().unwrap();
        let tangent = Brush::cuboid(0, [4., 0., 0.], [5., 3., 1.], "m");
        let (q, _) = d.cut(&[id], &tangent, "cut").unwrap();
        assert_eq!(q, d);
        let all = Brush::cuboid(0, [-1.; 3], [5.; 3], "m");
        assert!(d.cut(&[id], &all, "cut").unwrap().0.brushes.is_empty());
        let recess = Brush::cuboid(0, [1., 1., 0.25], [2., 2., 1.], "m");
        assert!(
            (d.cut(&[id], &recess, "m")
                .unwrap()
                .0
                .brushes
                .iter()
                .map(volume)
                .sum::<f64>()
                - 5.75)
                .abs()
                < 1e-7
        );
        let bad = Brush::cuboid(0, [1.01, 1., -1.], [2., 2., 1.], "m");
        assert!(d.cut(&[id], &bad, "m").is_err());
    }
}
#[cfg(test)]
mod atomic_tests {
    use super::*;
    #[test]
    fn brush_cut_multitarget_noop_order_atomic_grid_and_budget() {
        let mut d = Document::empty();
        let a = d.insert(Brush::cuboid(0, [0.; 3], [2.; 3], "m"));
        let b = d.insert(Brush::cuboid(0, [4., 0., 0.], [6., 2., 2.], "m"));
        d.group("parts", vec![b, a]).unwrap();
        let far = Brush::cuboid(0, [10.; 3], [11.; 3], "m");
        assert_eq!(d.cut(&[a, b], &far, "m").unwrap().0, d);
        assert!(d.cut(&[a, a], &far, "m").is_err());
        let cutter = Brush::cuboid(0, [1.01, 0.5, 0.5], [5., 1.5, 1.5], "m");
        assert!(d.cut(&[b, a], &cutter, "m").is_err());
        assert_eq!(d.groups[0].members, vec![b, a]);
        let valid = Brush::cuboid(0, [1., 0.5, 0.5], [5., 1.5, 1.5], "m");
        let (q, _) = d.cut(&[a, b], &valid, "m").unwrap();
        q.validate_authoring().unwrap();
        // Partition interiors never overlap at a deterministic set of off-boundary samples.
        for x in 0..48 {
            for y in 0..16 {
                for z in 0..16 {
                    let p = [
                        x as f64 * 0.125 + 0.03125,
                        y as f64 * 0.125 + 0.03125,
                        z as f64 * 0.125 + 0.03125,
                    ];
                    let count = q
                        .brushes
                        .iter()
                        .filter(|b| b.faces.iter().all(|f| dot(f.n, p) < f.d - 1e-8))
                        .count();
                    assert!(count <= 1);
                    let source = d
                        .brushes
                        .iter()
                        .any(|b| b.faces.iter().all(|f| dot(f.n, p) < f.d));
                    let removed = valid.faces.iter().all(|f| dot(f.n, p) < f.d);
                    assert_eq!(count == 1, source && !removed);
                }
            }
        }
    }
}
#[cfg(test)]
mod collision_tests {
    use super::*;
    #[test]
    fn brush_cut_doorway_walk_and_overhead_clearance() {
        let mut d = Document::empty();
        d.insert(Brush::cuboid(0, [-5., -0.5, -5.], [5., 0., 5.], "m"));
        let wall = d.insert(Brush::cuboid(0, [-3., 0., 0.], [3., 3., 0.5], "m"));
        d.insert(Brush::cuboid(0, [-2., 2.75, -1.], [2., 2.875, 1.5], "m"));
        let cutter = Brush::cuboid(0, [-0.5, 0., -1.], [0.5, 2.25, 1.], "m");
        let (q, _) = d.cut(&[wall], &cutter, "m").unwrap();
        let mut door = [0., 1.7, -2.];
        let mut blocked = [1., 1.7, -2.];
        for _ in 0..40 {
            door = q.walk(door, [0., -0.03, 0.1]);
            blocked = q.walk(blocked, [0., -0.03, 0.1]);
        }
        assert!(door[2] > 1.5, "{door:?}");
        assert!(blocked[2] < 0., "{blocked:?}");
        q.validate_authoring().unwrap();
    }
}
#[cfg(test)]
mod oblique_tests {
    use super::*;
    #[test]
    fn brush_cut_oblique_lattice_partition() {
        let mut d = Document::empty();
        let id = d.insert(Brush::cuboid(0, [0.; 3], [4.; 3], "m"));
        let cutter = super::super::modeling::extrude(
            &[[0., 0., 0.], [2., 0., 0.], [0., 2., 0.]],
            [0., 0., 1.],
            4.,
            "m",
            Classification::Architectural,
        )
        .unwrap();
        let (q, ids) = d.cut(&[id], &cutter, "cut").unwrap();
        q.validate_authoring().unwrap();
        assert_eq!(ids, vec![id]);
        assert_eq!(q.brushes[0].faces.len(), 7);
        assert!(q.brushes[0].ray([1., 0.5, -1.], [0., 0., 1.]).is_none());
        assert!(q.brushes[0].ray([2., 2., -1.], [0., 0., 1.]).is_some());
    }
}
