//! Gesture-local corners and deterministic incremental convex hull reconstruction.
use super::*;
#[derive(Clone, Debug)]
pub struct Corner {
    pub point: V,
    pub faces: Vec<u64>,
}
impl Brush {
    fn on_edge(&self, p: V) -> bool {
        p.iter().all(|x| x.is_finite() && x.abs() <= LIMIT)
            && self.faces.iter().all(|f| dot(f.n, p) <= f.d + EPS * 4.)
            && self
                .faces
                .iter()
                .filter(|f| (dot(f.n, p) - f.d).abs() < EPS * 4.)
                .count()
                >= 2
    }
    pub(super) fn validate_edge_points(&self) -> Result<(), String> {
        if self.edge_points.len() > 196 {
            return Err("Edge vertex limit exceeded".into());
        }
        for (i, p) in self.edge_points.iter().enumerate() {
            if !self.on_edge(*p)
                || self.edge_points[..i]
                    .iter()
                    .any(|q| dot(sub(*p, *q), sub(*p, *q)) < EPS * EPS)
            {
                return Err("Invalid or duplicate edge vertex".into());
            }
        }
        Ok(())
    }
    pub(super) fn retain_edge_points(&mut self) {
        self.edge_points = self
            .edge_points
            .iter()
            .copied()
            .filter(|p| self.on_edge(*p))
            .collect();
    }
    /// Insert a persistent vertex without changing the solid's shape.
    pub fn splice_edge(&self, point: V) -> Result<Self, String> {
        if !self.topology.is_empty() {
            return self.splice_surface(point);
        }
        if !self.on_edge(point) {
            return Err("Splice point must lie on an existing edge".into());
        }
        if self
            .corners()?
            .iter()
            .any(|c| dot(sub(c.point, point), sub(c.point, point)) < EPS * EPS * 16.)
        {
            return Err("An existing vertex is already at this point".into());
        }
        let mut result = self.clone();
        result.edge_points.push(point);
        result.polygons()?;
        Ok(result)
    }

    pub fn corners(&self) -> Result<Vec<Corner>, String> {
        let mut points: Vec<V> = vec![];
        for p in self.polygons()?.into_iter().flat_map(|p| p.points) {
            if !points
                .iter()
                .any(|q| dot(sub(*q, p), sub(*q, p)) < EPS * EPS)
            {
                points.push(p);
            }
        }
        for &p in &self.edge_points {
            if !points
                .iter()
                .any(|q| dot(sub(*q, p), sub(*q, p)) < EPS * EPS)
            {
                points.push(p);
            }
        }
        points.sort_by(|a, b| {
            a[0].total_cmp(&b[0])
                .then(a[1].total_cmp(&b[1]))
                .then(a[2].total_cmp(&b[2]))
        });
        Ok(points
            .into_iter()
            .map(|point| Corner {
                point,
                faces: self
                    .faces
                    .iter()
                    .filter(|f| (dot(f.n, point) - f.d).abs() < EPS * 4.)
                    .map(|f| f.id)
                    .collect(),
            })
            .collect())
    }
    /// Source indices refer to `corners()` on this exact before-brush. No persistent mesh IDs.
    pub fn move_corners(&self, selected: &[usize], delta: V) -> Result<Self, String> {
        if !self.topology.is_empty() || !self.edge_points.is_empty() {
            return self.move_surface(selected, delta);
        }
        match self.move_hull(selected, delta) {
            Ok(result) => {
                let after = result.corners()?;
                let source = self.corners()?;
                if source.iter().enumerate().all(|(i, c)| {
                    let target = if selected.contains(&i) {
                        add(c.point, delta)
                    } else {
                        c.point
                    };
                    after
                        .iter()
                        .any(|c| dot(sub(c.point, target), sub(c.point, target)) < EPS * EPS * 16.)
                }) {
                    Ok(result)
                } else {
                    self.move_surface(selected, delta)
                }
            }
            Err(e) if e == "Selected point is no longer a distinct hull corner" => {
                self.move_surface(selected, delta)
            }
            Err(e) => Err(e),
        }
    }
    fn move_hull(&self, selected: &[usize], delta: V) -> Result<Self, String> {
        let source = self.corners()?;
        if selected.is_empty() || selected.iter().any(|i| *i >= source.len()) {
            return Err("Select a source corner".into());
        }
        if !delta.iter().all(|x| x.is_finite()) {
            return Err("Nonfinite vertex translation".into());
        }
        if delta == [0.; 3] {
            return Ok(self.clone());
        }
        let points: Vec<V> = source
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if selected.contains(&i) {
                    add(c.point, delta)
                } else {
                    c.point
                }
            })
            .collect();
        if points
            .iter()
            .flatten()
            .any(|x| !x.is_finite() || x.abs() > LIMIT)
        {
            return Err("Vertex outside +/-4096".into());
        }
        for &i in selected {
            if points
                .iter()
                .enumerate()
                .any(|(j, p)| i != j && dot(sub(*p, points[i]), sub(*p, points[i])) <= EPS * EPS)
            {
                return Err("Selected corner merges with another corner".into());
            }
        }
        // A 32-plane hull has at most 60 corners plus 196 editable edge points.
        // Incremental insertion visits O(n) facets per point, never point triples.
        if points.len() > 256 {
            return Err("Source corner limit exceeded".into());
        }
        let farthest = |score: &dyn Fn(usize) -> f64| {
            (0..points.len())
                .max_by(|a, b| score(*a).total_cmp(&score(*b)).then(b.cmp(a)))
                .unwrap()
        };
        let a = 0;
        let b = farthest(&|i| dot(sub(points[i], points[a]), sub(points[i], points[a])));
        let c = farthest(&|i| {
            let n = cross(sub(points[b], points[a]), sub(points[i], points[a]));
            dot(n, n)
        });
        let normal = cross(sub(points[b], points[a]), sub(points[c], points[a]));
        if dot(normal, normal) < EPS * EPS {
            return Err("Degenerate vertex hull".into());
        }
        let n = unit(normal);
        let d = farthest(&|i| dot(n, sub(points[i], points[a])).abs());
        if dot(n, sub(points[d], points[a])).abs() < EPS {
            return Err("Flat vertex hull".into());
        }
        let interior = mul(
            add(add(points[a], points[b]), add(points[c], points[d])),
            0.25,
        );
        let orient = |mut t: [usize; 3]| {
            if dot(
                cross(
                    sub(points[t[1]], points[t[0]]),
                    sub(points[t[2]], points[t[0]]),
                ),
                sub(interior, points[t[0]]),
            ) > 0.
            {
                t.swap(1, 2);
            }
            t
        };
        let plane = |t: [usize; 3]| {
            let n = unit(cross(
                sub(points[t[1]], points[t[0]]),
                sub(points[t[2]], points[t[0]]),
            ));
            (n, dot(n, points[t[0]]))
        };
        let mut tris = vec![
            orient([a, b, c]),
            orient([a, d, b]),
            orient([a, c, d]),
            orient([b, d, c]),
        ];
        for i in 0..points.len() {
            if [a, b, c, d].contains(&i) {
                continue;
            }
            let mut horizon = std::collections::BTreeMap::new();
            tris.retain(|t| {
                let (n, d) = plane(*t);
                if dot(n, points[i]) <= d + EPS {
                    return true;
                }
                for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let key = (x.min(y), x.max(y));
                    if horizon.remove(&key).is_none() {
                        horizon.insert(key, (x, y));
                    }
                }
                false
            });
            for (_, (x, y)) in horizon {
                tris.push(orient([x, y, i]));
            }
        }
        let mut planes: Vec<(V, f64)> = vec![];
        for t in tris {
            let (n, d) = plane(t);
            if !n.iter().all(|x| x.is_finite()) {
                return Err("Degenerate hull facet".into());
            }
            if !planes
                .iter()
                .any(|(m, e)| dot(sub(*m, n), sub(*m, n)) < EPS * EPS && (*e - d).abs() < EPS)
            {
                planes.push((n, d));
            }
        }
        if !(4..=32).contains(&planes.len()) {
            return Err("Hull requires more than 32 planes or is degenerate".into());
        }
        planes.sort_by(|(a, d), (b, e)| {
            a[0].total_cmp(&b[0])
                .then(a[1].total_cmp(&b[1]))
                .then(a[2].total_cmp(&b[2]))
                .then(d.total_cmp(e))
        });
        let unchanged: Vec<_> = planes
            .iter()
            .map(|(n, d)| {
                self.faces.iter().position(|f| {
                    dot(sub(f.n, *n), sub(f.n, *n)) < 1e-20 && (f.d - d).abs() < 1e-10
                })
            })
            .collect();
        let mut used: std::collections::BTreeSet<u64> = unchanged
            .iter()
            .flatten()
            .map(|i| self.faces[*i].id)
            .collect();
        let mut next = self.faces.iter().map(|f| f.id).max().unwrap_or(0);
        let mut faces = vec![];
        for (k, (n, d)) in planes.into_iter().enumerate() {
            if let Some(i) = unchanged[k] {
                faces.push(self.faces[i].clone());
                continue;
            }
            // Provenance: most shared source corners, closest outward normal, lowest ID.
            // With fewer than two shared corners, inherit closest-normal metadata but
            // allocate a fresh ID, so an unrelated active face can never be retargeted.
            let support = |f: &Face| {
                source
                    .iter()
                    .enumerate()
                    .filter(|(i, c)| {
                        c.faces.contains(&f.id) && (dot(n, points[*i]) - d).abs() < EPS * 4.
                    })
                    .count()
            };
            let original = self
                .faces
                .iter()
                .filter(|f| support(f) >= 2)
                .max_by(|a, b| {
                    support(a)
                        .cmp(&support(b))
                        .then(dot(a.n, n).total_cmp(&dot(b.n, n)))
                        .then(b.id.cmp(&a.id))
                })
                .unwrap_or_else(|| {
                    self.faces
                        .iter()
                        .max_by(|a, b| dot(a.n, n).total_cmp(&dot(b.n, n)).then(b.id.cmp(&a.id)))
                        .unwrap()
                });
            let mut f = original.clone();
            if support(original) < 2 || !used.insert(f.id) {
                next = next.checked_add(1).ok_or("Face identity exhausted")?;
                f.id = next;
            }
            f.n = n;
            f.d = d;
            faces.push(f);
        }
        faces.sort_by_key(|f| f.id);
        let mut result = Self {
            id: self.id,
            faces,
            edge_points: vec![],
            topology: vec![],
            class: self.class,
        };
        let hull = result.corners()?;
        result.edge_points = points
            .iter()
            .copied()
            .filter(|p| {
                result.on_edge(*p)
                    && !hull
                        .iter()
                        .any(|c| dot(sub(c.point, *p), sub(c.point, *p)) < EPS * EPS * 16.)
            })
            .collect();
        let corners = result.corners()?;
        for &i in selected {
            if !corners
                .iter()
                .any(|c| dot(sub(c.point, points[i]), sub(c.point, points[i])) < EPS * EPS * 16.)
            {
                return Err("Selected point is no longer a distinct hull corner".into());
            }
        }
        Ok(result)
    }
}
