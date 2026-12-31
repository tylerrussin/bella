//! Pure convex modeling. IDs/materials of surviving boundaries are retained.
use super::*;
pub fn profile(points: &[V], normal: V) -> Result<Vec<V>, String> {
    if normal.iter().any(|x| !x.is_finite()) || dot(normal, normal) < EPS * EPS {
        return Err("Invalid profile normal".into());
    }
    if !(3..=30).contains(&points.len()) {
        return Err("Profile needs 3..30 corners".into());
    }
    if points
        .iter()
        .flatten()
        .any(|x| !x.is_finite() || x.abs() > LIMIT)
    {
        return Err("Invalid profile coordinates".into());
    }
    let mut p = points.to_vec();
    let n = unit(normal);
    let d = dot(n, p[0]);
    if p.iter().any(|x| (dot(n, *x) - d).abs() > 1e-7) {
        return Err("Profile points must lie on the workplane".into());
    }
    let area = (0..p.len())
        .map(|i| dot(cross(p[i], p[(i + 1) % p.len()]), n))
        .sum::<f64>();
    if area < 0. {
        p.reverse();
    }
    // Each other corner must be strictly on the interior side of each directed edge.
    for i in 0..p.len() {
        let a = p[i];
        let b = p[(i + 1) % p.len()];
        let inward = cross(n, sub(b, a));
        if dot(inward, inward) < EPS * EPS {
            return Err("Duplicate profile corner".into());
        }
        for j in 0..p.len() {
            if j != i && j != (i + 1) % p.len() && dot(inward, sub(p[j], a)) <= EPS {
                return Err("Profile must be closed, strictly convex and non-crossing".into());
            }
        }
    }
    Ok(p)
}
/// Validate an ordered simple polygon, preserving inward corners and winding.
pub fn outline(points: &[V], normal: V) -> Result<Vec<V>, String> {
    if !(3..=30).contains(&points.len()) {
        return Err("Shape needs 3..30 corners".into());
    }
    if normal.iter().any(|x| !x.is_finite())
        || dot(normal, normal) < EPS * EPS
        || points
            .iter()
            .flatten()
            .any(|x| !x.is_finite() || x.abs() > LIMIT)
    {
        return Err("Invalid shape coordinates or plane".into());
    }
    let n = unit(normal);
    let d = dot(n, points[0]);
    if points.iter().any(|p| (dot(n, *p) - d).abs() > 1e-7) {
        return Err("Shape must lie on the workplane".into());
    }
    let turn = |a: V, b: V, c: V| dot(cross(sub(b, a), sub(c, a)), n);
    let on = |a: V, b: V, p: V| turn(a, b, p).abs() <= EPS && dot(sub(p, a), sub(p, b)) <= EPS;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        if dot(sub(a, b), sub(a, b)) < EPS * EPS {
            return Err("Duplicate shape corner".into());
        }
        let c = points[(i + 2) % points.len()];
        if turn(a, b, c).abs() <= EPS && dot(sub(a, b), sub(c, b)) > EPS {
            return Err("Shape segments overlap".into());
        }
        for j in i + 1..points.len() {
            if j == i + 1 || (i == 0 && j == points.len() - 1) {
                continue;
            }
            let c = points[j];
            let d = points[(j + 1) % points.len()];
            if (turn(a, b, c) * turn(a, b, d) < 0. && turn(c, d, a) * turn(c, d, b) < 0.)
                || on(a, b, c)
                || on(a, b, d)
                || on(c, d, a)
                || on(c, d, b)
            {
                return Err("Shape segments must not cross or touch".into());
            }
        }
    }
    let area = (1..points.len() - 1)
        .map(|i| turn(points[0], points[i], points[i + 1]))
        .sum::<f64>();
    if area.abs() <= EPS {
        return Err("Shape has no area".into());
    }
    let mut result = points.to_vec();
    if area < 0. {
        result.reverse();
    }
    Ok(result)
}

/// Ear clipping uses only existing vertices, retaining the authoring lattice.
pub fn profile_parts(points: &[V], normal: V) -> Result<Vec<Vec<V>>, String> {
    if let Ok(p) = profile(points, normal) {
        return Ok(vec![p]);
    }
    let mut p = outline(points, normal)?;
    let n = unit(normal);
    let turn = |a: V, b: V, c: V| dot(cross(sub(b, a), sub(c, a)), n);
    // Collinear forward points need no separate solid boundary.
    loop {
        let remove = (0..p.len()).find(|&i| {
            turn(p[(i + p.len() - 1) % p.len()], p[i], p[(i + 1) % p.len()]).abs() <= EPS
        });
        if let Some(i) = remove.filter(|_| p.len() > 3) {
            p.remove(i);
        } else {
            break;
        }
    }
    let mut parts = vec![];
    while p.len() > 3 {
        let ear = (0..p.len())
            .find(|&i| {
                let prev = (i + p.len() - 1) % p.len();
                let next = (i + 1) % p.len();
                let (a, b, c) = (p[prev], p[i], p[next]);
                turn(a, b, c) > EPS
                    && !(0..p.len()).any(|j| {
                        j != prev
                            && j != i
                            && j != next
                            && turn(a, b, p[j]) >= -EPS
                            && turn(b, c, p[j]) >= -EPS
                            && turn(c, a, p[j]) >= -EPS
                    })
            })
            .ok_or("Cannot triangulate shape")?;
        parts.push(vec![
            p[(ear + p.len() - 1) % p.len()],
            p[ear],
            p[(ear + 1) % p.len()],
        ]);
        p.remove(ear);
    }
    parts.push(p);
    Ok(parts)
}
/// Rectilinear cuts use boundary-aligned rectangles rather than triangulation
/// diagonals, which can create off-lattice intermediate subtraction fragments.
pub fn cut_profile_parts(points: &[V], normal: V) -> Result<Vec<Vec<V>>, String> {
    if let Ok(p) = profile(points, normal) {
        return Ok(vec![p]);
    }
    let p = outline(points, normal)?;
    let origin = p[0];
    let u = unit(sub(p[1], origin));
    let v = cross(unit(normal), u);
    let local: Vec<_> = p
        .iter()
        .map(|p| {
            let delta = sub(*p, origin);
            [dot(delta, u), dot(delta, v)]
        })
        .collect();
    for i in 0..local.len() {
        let a = local[i];
        let b = local[(i + 1) % local.len()];
        if (a[0] - b[0]).abs() > 1e-7 && (a[1] - b[1]).abs() > 1e-7 {
            return profile_parts(points, normal);
        }
    }
    let mut levels: Vec<_> = local.iter().map(|p| p[1]).collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    // Each horizontal strip has disjoint inside intervals. Extend identical
    // intervals across adjacent strips to keep cutter/fragment counts small.
    let mut rectangles: Vec<[f64; 4]> = vec![];
    for level in levels.windows(2) {
        let middle = (level[0] + level[1]) * 0.5;
        let mut crossings = vec![];
        for i in 0..local.len() {
            let a = local[i];
            let b = local[(i + 1) % local.len()];
            if (a[1] > middle) != (b[1] > middle) {
                crossings.push(a[0] + (middle - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
            }
        }
        crossings.sort_by(f64::total_cmp);
        if crossings.len() % 2 != 0 {
            return Err("Cannot partition rectilinear cut profile".into());
        }
        for interval in crossings.chunks_exact(2) {
            if let Some(rect) = rectangles.iter_mut().find(|r| {
                (r[0] - interval[0]).abs() < 1e-7
                    && (r[2] - interval[1]).abs() < 1e-7
                    && (r[3] - level[0]).abs() < 1e-7
            }) {
                rect[3] = level[1];
            } else {
                rectangles.push([interval[0], level[0], interval[1], level[1]]);
            }
        }
    }
    let point = |x, y| add(origin, add(mul(u, x), mul(v, y)));
    rectangles
        .into_iter()
        .map(|r| {
            profile(
                &[
                    point(r[0], r[1]),
                    point(r[2], r[1]),
                    point(r[2], r[3]),
                    point(r[0], r[3]),
                ],
                normal,
            )
        })
        .collect()
}

pub fn extrude(
    points: &[V],
    normal: V,
    distance: f64,
    material: &str,
    class: Classification,
) -> Result<Brush, String> {
    if !distance.is_finite() || distance.abs() < EPS {
        return Err("Extrusion distance must be nonzero".into());
    }
    let n = unit(normal);
    let mut p = profile(points, n)?;
    let dir = if distance > 0. {
        n
    } else {
        p.reverse();
        mul(n, -1.)
    };
    let d = dot(dir, p[0]);
    let mut faces = vec![
        Face::new(1, mul(dir, -1.), -d, material),
        Face::new(2, dir, d + distance.abs(), material),
    ];
    for i in 0..p.len() {
        let out = unit(cross(sub(p[(i + 1) % p.len()], p[i]), dir));
        faces.push(Face::new(i as u64 + 3, out, dot(out, p[i]), material));
    }
    let b = Brush {
        id: 0,
        faces,
        edge_points: vec![],
        topology: vec![],
        class,
    };
    b.polygons()?;
    Ok(b)
}
impl Brush {
    pub fn push_pull(&self, id: u64, h: f64) -> Result<Self, String> {
        self.push_pull_faces(&[id], h)
    }
    pub fn push_pull_faces(&self, ids: &[u64], h: f64) -> Result<Self, String> {
        if ids.is_empty()
            || !h.is_finite()
            || ids.iter().any(|id| !self.faces.iter().any(|f| f.id == *id))
        {
            return Err("Select valid faces and a finite Push/Pull distance".into());
        }
        if !self.topology.is_empty() {
            let source = self.corners()?;
            let mut targets = vec![];
            for c in &source {
                let mut basis: Vec<(V, f64)> = vec![];
                for (i, face) in self
                    .faces
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| ids.contains(&f.id))
                {
                    if !self.topology[i]
                        .iter()
                        .any(|p| dot(sub(*p, c.point), sub(*p, c.point)) < EPS * EPS)
                    {
                        continue;
                    }
                    let mut n = face.n;
                    let mut distance = h;
                    for (q, d) in &basis {
                        let projection = dot(n, *q);
                        n = sub(n, mul(*q, projection));
                        distance -= projection * d;
                    }
                    let length = dot(n, n).sqrt();
                    if length < 1e-10 {
                        if distance.abs() > 1e-7 {
                            return Err("Selected face offsets conflict at a shared vertex".into());
                        }
                    } else {
                        basis.push((mul(n, 1. / length), distance / length));
                    }
                }
                let delta = basis.iter().fold([0.; 3], |a, (n, d)| add(a, mul(*n, *d)));
                targets.push(add(c.point, delta));
            }
            return self.retarget_surface(&targets);
        }
        let mut b = self.clone();
        for face in &mut b.faces {
            if ids.contains(&face.id) {
                face.d += h;
            }
        }
        // Rebuild from a containing bounds brush by clipping. This removes only proven
        // redundant source planes and then restores original boundary identities.
        let mut result = Brush::cuboid(self.id, [-LIMIT; 3], [LIMIT; 3], &self.faces[0].material);
        result.class = self.class;
        for plane in &b.faces {
            result = result.clip(plane.clone())?;
        }
        for f in &mut result.faces {
            if let Some(source) = b
                .faces
                .iter()
                .find(|a| dot(a.n, f.n) > 1. - 1e-10 && (a.d - f.d).abs() < 1e-7)
            {
                *f = source.clone();
            } else {
                return Err("Unbounded face offset".into());
            }
        }
        result.edge_points = self.edge_points.clone();
        result.retain_edge_points();
        result.polygons()?;
        Ok(result)
    }
    pub fn edges(&self) -> Result<Vec<(u64, u64, V, V)>, String> {
        let polys = self.polygons()?;
        let mut result = vec![];
        for (i, a) in polys.iter().enumerate() {
            for b in polys.iter().skip(i + 1) {
                let shared: Vec<_> = a
                    .points
                    .iter()
                    .copied()
                    .filter(|p| {
                        b.points
                            .iter()
                            .any(|q| dot(sub(*p, *q), sub(*p, *q)) < EPS * EPS)
                    })
                    .collect();
                if shared.len() == 2 {
                    let mut ids = [self.faces[a.face].id, self.faces[b.face].id];
                    ids.sort();
                    result.push((ids[0], ids[1], shared[0], shared[1]));
                }
            }
        }
        result.sort_by_key(|e| (e.0, e.1));
        Ok(result)
    }
    pub fn chamfer(&self, a: u64, b: u64, setback: f64, material: &str) -> Result<Self, String> {
        if !setback.is_finite() || setback <= EPS {
            return Err("Chamfer setback must be positive".into());
        }
        let (_, _, p, _) = self
            .edges()?
            .into_iter()
            .find(|e| (e.0 == a && e.1 == b) || (e.0 == b && e.1 == a))
            .ok_or("Selected exterior edge disappeared")?;
        let f = self.faces.iter().find(|f| f.id == a).unwrap();
        let g = self.faces.iter().find(|f| f.id == b).unwrap();
        let c = dot(f.n, g.n);
        let sin = (1. - c * c).sqrt();
        if sin < 1e-6 {
            return Err("Nearly flat edge".into());
        }
        let n = add(f.n, g.n);
        let plane = Face::new(0, n, dot(n, p) - setback * sin, material);
        let result = self.clip(plane)?;
        if self.topology.is_empty()
            && (result.faces.len() != self.faces.len() + 1
                || result.faces.iter().any(|f| f.id == a || f.id == b) == false)
        {
            return Err("Chamfer removes adjacent topology; reduce setback".into());
        }
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brush_modeling_profiles_signed_caps_and_grid() {
        let p = vec![[0., 0., 0.], [0.5, 0., 0.], [0.5, 0., 4.], [0., 0., 4.]];
        for h in [3., -3., 0.0625] {
            let b = extrude(&p, [0., 1., 0.], h, "m", Classification::Architectural).unwrap();
            Grid::default().brush(&b).unwrap();
            assert_eq!(b.faces.len(), 6);
        }
        let mut crossed = p.clone();
        crossed.swap(1, 2);
        assert!(profile(&crossed, [0., 1., 0.]).is_err());
        assert!(extrude(&p, [0., 1., 0.], 0., "m", Classification::Architectural).is_err());
    }
    #[test]
    fn brush_modeling_face_and_equal_setback() {
        let b = Brush::cuboid(1, [0.; 3], [2.; 3], "m");
        let q = b.push_pull(4, 1.).unwrap();
        assert_eq!(q.bounds().unwrap().1[1], 3.);
        assert!(b.push_pull(4, -2.).is_err());
        let q = b.chamfer(2, 4, 0.5, "bevel").unwrap();
        Grid::default().brush(&q).unwrap();
        let f = q.faces.last().unwrap();
        assert!((dot(f.n, [1.5, 2., 1.]) - f.d).abs() < 1e-8);
        assert!((dot(f.n, [2., 1.5, 1.]) - f.d).abs() < 1e-8);
        assert!(b.chamfer(2, 4, 3., "m").is_err());
    }
}
#[cfg(test)]
mod edge_tests {
    use super::*;
    #[test]
    fn brush_modeling_nonorthogonal_measured_chamfer_and_metadata() {
        let points = vec![[0., 0., 0.], [4., 0., 0.], [4., 3., 0.]];
        let b = extrude(
            &points,
            [0., 0., 1.],
            2.,
            "source",
            Classification::Architectural,
        )
        .unwrap();
        let (a, c, p, q) = b
            .edges()
            .unwrap()
            .into_iter()
            .find(|e| {
                (e.2[0] - 4.).abs() < 1e-7
                    && (e.2[1] - 3.).abs() < 1e-7
                    && (e.3[0] - 4.).abs() < 1e-7
                    && (e.3[1] - 3.).abs() < 1e-7
            })
            .unwrap();
        let result = b.chamfer(a, c, 1.25, "bevel").unwrap();
        Grid::default().brush(&result).unwrap();
        let bevel = result.faces.last().unwrap();
        assert_eq!(bevel.material, "bevel");
        let direction = unit(sub(q, p));
        for id in [a, c] {
            let source = result.faces.iter().find(|f| f.id == id).unwrap();
            let boundary = result
                .corners()
                .unwrap()
                .into_iter()
                .find(|corner| corner.faces.contains(&id) && corner.faces.contains(&bevel.id))
                .unwrap()
                .point;
            let delta = sub(boundary, p);
            let perpendicular = sub(delta, mul(direction, dot(delta, direction)));
            assert!((dot(perpendicular, perpendicular).sqrt() - 1.25).abs() < 1e-7);
            assert_eq!(source, b.faces.iter().find(|f| f.id == id).unwrap());
        }
        let incompatible = b.chamfer(a, c, 0.1, "bevel").unwrap();
        assert!(Grid::default().brush(&incompatible).is_err());
    }
}
#[cfg(test)]
mod profile_limit_tests {
    use super::*;
    #[test]
    fn brush_modeling_profile_cap_limit_and_incompatible_normal_sweep() {
        let circle = |count: usize| {
            (0..count)
                .map(|i| {
                    let a = i as f64 * std::f64::consts::TAU / count as f64;
                    [a.cos() * 16., a.sin() * 16., 0.]
                })
                .collect::<Vec<_>>()
        };
        let b = extrude(&circle(30), [0., 0., 1.], 1., "m", Classification::Prop).unwrap();
        assert_eq!(b.faces.len(), 32);
        assert!(extrude(&circle(31), [0., 0., 1.], 1., "m", Classification::Prop).is_err());
        let p = vec![[0., 0., 0.], [1., 0., 0.], [1., 1., -0.75], [0., 1., -0.75]];
        let normal = [0., 0.6, 0.8];
        let g = Grid::default();
        g.brush(&extrude(&p, normal, 1.25, "m", Classification::Architectural).unwrap())
            .unwrap();
        assert!(
            g.brush(&extrude(&p, normal, 1., "m", Classification::Architectural).unwrap())
                .is_err()
        );
    }
}

#[cfg(test)]
mod rectilinear_cut_tests {
    use super::*;
    #[test]
    fn staircase_cut_rectangles_preserve_area_grid_plane_and_both_windings() {
        for axis in 0..3 {
            for sign in [-1., 1.] {
                let mut normal = [0.; 3];
                normal[axis] = sign;
                let mut u = [0.; 3];
                u[(axis + 1) % 3] = 1.;
                let v = cross(normal, u);
                let origin = [0.0625, 0.1875, 0.3125];
                let point = |x, y| add(origin, add(mul(u, x), mul(v, y)));
                let profile_points = vec![
                    point(0., 0.),
                    point(2., 0.),
                    point(2., 0.25),
                    point(1.5, 0.25),
                    point(1.5, 0.5),
                    point(1., 0.5),
                    point(1., 0.75),
                    point(0.5, 0.75),
                    point(0.5, 1.),
                    point(0., 1.),
                ];
                for reverse in [false, true] {
                    let mut points = profile_points.clone();
                    if reverse {
                        points.reverse();
                    }
                    let parts = cut_profile_parts(&points, normal).unwrap();
                    assert_eq!(parts.len(), 4);
                    let mut area = 0.;
                    for part in parts {
                        assert_eq!(part.len(), 4);
                        assert!(part.iter().all(|p| Grid::default().contains(*p)
                            && (dot(normal, *p) - dot(normal, origin)).abs() < 1e-7));
                        area += (0..part.len())
                            .map(|i| dot(cross(part[i], part[(i + 1) % part.len()]), normal))
                            .sum::<f64>()
                            * 0.5;
                        for depth in [-0.5, 0.5] {
                            Grid::default()
                                .brush(
                                    &extrude(
                                        &part,
                                        normal,
                                        depth,
                                        "m",
                                        Classification::Architectural,
                                    )
                                    .unwrap(),
                                )
                                .unwrap();
                        }
                    }
                    assert!((area - 1.25).abs() < 1e-7);
                }
            }
        }
        let general = vec![
            [0., 0., 0.],
            [3., 0., 0.],
            [3., 2., 0.],
            [1., 1., 0.],
            [0., 2., 0.],
        ];
        assert_eq!(
            cut_profile_parts(&general, [0., 0., 1.]).unwrap(),
            profile_parts(&general, [0., 0., 1.]).unwrap()
        );
    }
}
