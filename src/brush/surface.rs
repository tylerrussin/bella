//! Connected surfaces keep every unselected vertex in place, including concave bends.
//! Accepted surfaces have a nonempty visibility kernel, allowing exact solid decomposition.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn same(a: V, b: V) -> bool {
    dot(sub(a, b), sub(a, b)) < EPS * EPS
}
fn plane(t: [V; 3]) -> (V, f64) {
    let n = unit(cross(sub(t[1], t[0]), sub(t[2], t[0])));
    (n, dot(n, t[0]))
}
fn segment_point(p: V, a: V, b: V) -> Option<f64> {
    let d = sub(b, a);
    let length = dot(d, d);
    if length <= EPS * EPS {
        return None;
    }
    let t = dot(sub(p, a), d) / length;
    (t > EPS && t < 1. - EPS && same(p, add(a, mul(d, t)))).then_some(t)
}
fn triangle_hit(t: [V; 3], o: V, d: V) -> Option<f64> {
    let e1 = sub(t[1], t[0]);
    let e2 = sub(t[2], t[0]);
    let h = cross(d, e2);
    let det = dot(e1, h);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = sub(o, t[0]);
    let u = dot(s, h) / det;
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    let distance = dot(e2, q) / det;
    (u >= -1e-8 && v >= -1e-8 && u + v <= 1. + 1e-8 && distance >= 0.).then_some(distance)
}
fn surfaces_cross(a: [V; 3], b: [V; 3]) -> bool {
    if (0..3).any(|i| {
        let (amin, amax) = a
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p[i]), hi.max(p[i]))
            });
        let (bmin, bmax) = b
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p[i]), hi.max(p[i]))
            });
        amax < bmin - EPS || bmax < amin - EPS
    }) {
        return false;
    }
    let shared: Vec<_> = a
        .iter()
        .copied()
        .filter(|p| b.iter().any(|q| same(*p, *q)))
        .collect();
    let (n, d) = plane(a);
    let coplanar = b.iter().all(|p| (dot(n, *p) - d).abs() < EPS);
    if !coplanar {
        for (x, y) in [(a, b), (b, a)] {
            for i in 0..3 {
                let direction = sub(x[(i + 1) % 3], x[i]);
                if let Some(t) = triangle_hit(y, x[i], direction) {
                    if t <= 1. + 1e-8 {
                        let point = add(x[i], mul(direction, t));
                        if !shared.iter().any(|p| same(*p, point)) {
                            return true;
                        }
                    }
                }
            }
        }
        return false;
    }
    let axis = (0..3)
        .max_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs()))
        .unwrap();
    let orient = |x: V, y: V, z: V| cross(sub(y, x), sub(z, x))[axis];
    let on_segment = |p: V, x: V, y: V| {
        orient(x, y, p).abs() < EPS * EPS && dot(sub(p, x), sub(p, y)) <= EPS * EPS
    };
    for (x, y) in [(a, b), (b, a)] {
        for p in x {
            if shared.iter().any(|q| same(p, *q)) {
                continue;
            }
            let sides = [
                orient(y[0], y[1], p),
                orient(y[1], y[2], p),
                orient(y[2], y[0], p),
            ];
            if sides.iter().all(|v| *v >= -EPS * EPS) || sides.iter().all(|v| *v <= EPS * EPS) {
                return true;
            }
        }
    }
    for i in 0..3 {
        for j in 0..3 {
            let (x, y) = (a[i], a[(i + 1) % 3]);
            let (u, v) = (b[j], b[(j + 1) % 3]);
            let p = orient(x, y, u);
            let q = orient(x, y, v);
            let r = orient(u, v, x);
            let s = orient(u, v, y);
            if p * q < -EPS * EPS * EPS * EPS && r * s < -EPS * EPS * EPS * EPS {
                return true;
            }
            if p.abs() < EPS * EPS && q.abs() < EPS * EPS {
                let shared_edge = (same(x, u) && same(y, v)) || (same(x, v) && same(y, u));
                if !shared_edge
                    && [(x, u, v), (y, u, v), (u, x, y), (v, x, y)]
                        .iter()
                        .any(|&(p, a, b)| {
                            on_segment(p, a, b) && !shared.iter().any(|q| same(p, *q))
                        })
                {
                    return true;
                }
            }
        }
    }
    false
}
/// Ear clipping retains collinear boundary vertices instead of skipping splices.
fn triangulate(points: &[V], normal: V) -> Result<Vec<[V; 3]>, String> {
    let mut ring: Vec<usize> = (0..points.len()).collect();
    let mut result = vec![];
    while ring.len() > 3 {
        let ear = (0..ring.len())
            .find(|&i| {
                let a = points[ring[(i + ring.len() - 1) % ring.len()]];
                let b = points[ring[i]];
                let c = points[ring[(i + 1) % ring.len()]];
                if dot(cross(sub(b, a), sub(c, a)), normal) <= EPS * EPS {
                    return false;
                }
                !ring.iter().any(|&j| {
                    let p = points[j];
                    !same(p, a)
                        && !same(p, b)
                        && !same(p, c)
                        && [(a, b), (b, c), (c, a)]
                            .iter()
                            .all(|&(x, y)| dot(cross(sub(y, x), sub(p, x)), normal) >= -EPS * EPS)
                })
            })
            .ok_or("Connected face folds over itself or collapses")?;
        result.push([
            points[ring[(ear + ring.len() - 1) % ring.len()]],
            points[ring[ear]],
            points[ring[(ear + 1) % ring.len()]],
        ]);
        ring.remove(ear);
    }
    if ring.len() == 3 {
        result.push([points[ring[0]], points[ring[1]], points[ring[2]]]);
    }
    Ok(result)
}
impl Brush {
    fn connected_triangles(&self) -> Result<Vec<([V; 3], Face)>, String> {
        if !self.topology.is_empty() {
            return Ok(self
                .topology
                .iter()
                .copied()
                .zip(self.faces.iter().cloned())
                .collect());
        }
        let mut result = vec![];
        for polygon in self.polygons()? {
            let mut ring = vec![];
            for i in 0..polygon.points.len() {
                let a = polygon.points[i];
                let b = polygon.points[(i + 1) % polygon.points.len()];
                ring.push(a);
                let mut inserted: Vec<_> = self
                    .edge_points
                    .iter()
                    .filter_map(|&p| segment_point(p, a, b).map(|t| (t, p)))
                    .collect();
                inserted.sort_by(|a, b| a.0.total_cmp(&b.0));
                ring.extend(inserted.into_iter().map(|(_, p)| p));
            }
            for t in triangulate(&ring, self.faces[polygon.face].n)? {
                result.push((t, self.faces[polygon.face].clone()));
            }
        }
        Ok(result)
    }
    fn with_surface(&self, triangles: Vec<([V; 3], Face)>) -> Result<Self, String> {
        if !(4..=512).contains(&triangles.len()) {
            return Err("Connected surface requires 4..512 triangles".into());
        }
        let mut result = self.clone();
        result.faces.clear();
        result.edge_points.clear();
        result.topology.clear();
        let mut used = BTreeSet::new();
        let mut next = self.faces.iter().map(|f| f.id).max().unwrap_or(0);
        for (t, mut face) in triangles {
            if !used.insert(face.id) {
                next = next.checked_add(1).ok_or("Face identity exhausted")?;
                face.id = next;
                used.insert(next);
            }
            let (n, d) = plane(t);
            face.n = n;
            face.d = d;
            result.faces.push(face);
            result.topology.push(t);
        }
        result.polygons()?;
        Ok(result)
    }
    pub(super) fn move_surface(&self, selected: &[usize], delta: V) -> Result<Self, String> {
        let source = self.corners()?;
        if selected.is_empty() || selected.iter().any(|&i| i >= source.len()) {
            return Err("Select a source corner".into());
        }
        if !delta.iter().all(|x| x.is_finite()) {
            return Err("Nonfinite vertex translation".into());
        }
        if delta == [0.; 3] {
            return Ok(self.clone());
        }
        let targets: Vec<_> = source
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
        self.retarget_surface(&targets)
    }
    pub(super) fn retarget_surface(&self, targets: &[V]) -> Result<Self, String> {
        let source = self.corners()?;
        if targets.len() != source.len() {
            return Err("Missing connected vertex targets".into());
        }
        if source.iter().zip(targets).all(|(c, p)| same(c.point, *p)) {
            return Ok(self.clone());
        }
        if targets
            .iter()
            .flatten()
            .any(|x| !x.is_finite() || x.abs() > LIMIT)
        {
            return Err("Vertex outside +/-4096".into());
        }
        for i in 0..targets.len() {
            if targets
                .iter()
                .enumerate()
                .any(|(j, p)| i != j && same(*p, targets[i]))
            {
                return Err("Selected corner merges with another corner".into());
            }
        }
        let mut triangles = self.connected_triangles()?;
        for (t, _) in &mut triangles {
            for p in t {
                let i = source
                    .iter()
                    .position(|c| same(c.point, *p))
                    .ok_or("Missing connected source vertex")?;
                *p = targets[i];
            }
        }
        self.with_surface(triangles)
    }
    pub(super) fn splice_surface(&self, point: V) -> Result<Self, String> {
        if !point.iter().all(|x| x.is_finite() && x.abs() <= LIMIT) {
            return Err("Invalid splice point".into());
        }
        if self.corners()?.iter().any(|c| same(c.point, point)) {
            return Err("An existing vertex is already at this point".into());
        }
        let mut result = vec![];
        let mut split_count = 0;
        for (t, f) in self.connected_triangles()? {
            if let Some(i) = (0..3).find(|&i| segment_point(point, t[i], t[(i + 1) % 3]).is_some())
            {
                result.push(([t[i], point, t[(i + 2) % 3]], f.clone()));
                result.push(([point, t[(i + 1) % 3], t[(i + 2) % 3]], f));
                split_count += 1;
            } else {
                result.push((t, f));
            }
        }
        if split_count != 2 {
            return Err("Splice point must lie on an existing edge".into());
        }
        self.with_surface(result)
    }
    /// A point that sees every surface triangle yields nonoverlapping interior tetrahedra.
    fn surface_center(&self) -> Result<V, String> {
        let mut center = mul(
            self.topology
                .iter()
                .flatten()
                .fold([0.; 3], |a, p| add(a, *p)),
            1. / (self.topology.len() * 3) as f64,
        );
        for _ in 0..128 {
            let mut worst = 0f64;
            for f in &self.faces {
                let outside = dot(f.n, center) - f.d + EPS * 8.;
                if outside > 0. {
                    center = sub(center, mul(f.n, outside));
                    worst = worst.max(outside);
                }
            }
            if worst < EPS * 0.1 && self.faces.iter().all(|f| dot(f.n, center) < f.d - EPS * 4.) {
                return Ok(center);
            }
        }
        Err(
            "Connected edit folds the solid too far; use a smaller movement or split the object"
                .into(),
        )
    }
    pub(super) fn surface_polygons(&self) -> Result<Vec<Polygon>, String> {
        if self.topology.len() != self.faces.len() || !self.edge_points.is_empty() {
            return Err("Invalid connected surface records".into());
        }
        let mut points: Vec<V> = vec![];
        let mut edges: BTreeMap<(usize, usize), Vec<(usize, usize, usize)>> = BTreeMap::new();
        let mut volume = 0.;
        let origin = self.topology[0][0];
        for (i, &t) in self.topology.iter().enumerate() {
            if t.iter()
                .flatten()
                .any(|x| !x.is_finite() || x.abs() > LIMIT)
            {
                return Err("Vertex outside +/-4096".into());
            }
            let cross = cross(sub(t[1], t[0]), sub(t[2], t[0]));
            if dot(cross, cross) < EPS * EPS * EPS * EPS {
                return Err("Connected face collapses".into());
            }
            let (n, d) = plane(t);
            if dot(sub(n, self.faces[i].n), sub(n, self.faces[i].n)) > EPS * EPS
                || (d - self.faces[i].d).abs() > EPS
            {
                return Err("Connected face plane differs from its vertices".into());
            }
            volume += dot(
                sub(t[0], origin),
                crate::brush::cross(sub(t[1], origin), sub(t[2], origin)),
            ) / 6.;
            let ids: Vec<_> = t
                .iter()
                .map(|&p| {
                    if let Some(j) = points.iter().position(|&q| same(p, q)) {
                        j
                    } else {
                        points.push(p);
                        points.len() - 1
                    }
                })
                .collect();
            for j in 0..3 {
                let a = ids[j];
                let b = ids[(j + 1) % 3];
                edges
                    .entry((a.min(b), a.max(b)))
                    .or_default()
                    .push((a, b, i));
            }
        }
        if points.len() > 256 {
            return Err("Connected vertex limit exceeded".into());
        }
        if points.len() + self.topology.len() != edges.len() + 2 {
            return Err("Connected surface must enclose one solid without holes".into());
        }
        let mut adjacency = vec![vec![]; self.topology.len()];
        for shared in edges.values() {
            if shared.len() != 2 || shared[0].0 != shared[1].1 || shared[0].1 != shared[1].0 {
                return Err("Connected surface is open, folded, or has overlapping faces".into());
            }
            adjacency[shared[0].2].push(shared[1].2);
            adjacency[shared[1].2].push(shared[0].2);
        }
        let mut visited = BTreeSet::new();
        let mut pending = vec![0];
        while let Some(i) = pending.pop() {
            if visited.insert(i) {
                pending.extend(&adjacency[i]);
            }
        }
        if visited.len() != self.topology.len() || volume < 0.0001 {
            return Err("Connected solid is disconnected, inverted or flat".into());
        }
        self.surface_center()?;
        for i in 0..self.topology.len() {
            for j in i + 1..self.topology.len() {
                if surfaces_cross(self.topology[i], self.topology[j]) {
                    return Err("Connected faces cross; use a smaller movement".into());
                }
            }
        }
        Ok(self
            .topology
            .iter()
            .enumerate()
            .map(|(face, t)| Polygon {
                face,
                points: t.to_vec(),
            })
            .collect())
    }
    pub(super) fn surface_ray(&self, origin: V, dir: V) -> Option<(f64, usize)> {
        self.topology
            .iter()
            .enumerate()
            .filter_map(|(i, &t)| triangle_hit(t, origin, dir).map(|d| (d, i)))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
    }
    /// Convex cells for the existing swept-body collision solver.
    pub(super) fn collision_cells(&self) -> Vec<Vec<(V, f64)>> {
        if self.topology.is_empty() {
            return vec![self.faces.iter().map(|f| (f.n, f.d)).collect()];
        }
        let Ok(center) = self.surface_center() else {
            return vec![];
        };
        self.topology
            .iter()
            .map(|&t| {
                let interior = mul(add(add(t[0], t[1]), add(t[2], center)), 0.25);
                let mut planes = vec![plane(t)];
                for i in 0..3 {
                    let (mut n, mut d) = plane([center, t[i], t[(i + 1) % 3]]);
                    if dot(n, interior) > d {
                        n = mul(n, -1.);
                        d = -d;
                    }
                    planes.push((n, d));
                }
                planes
            })
            .collect()
    }
    pub(super) fn clip_surface(&self, mut cut: Face) -> Result<Self, String> {
        let distances: Vec<_> = self
            .topology
            .iter()
            .flatten()
            .map(|p| dot(cut.n, *p) - cut.d)
            .collect();
        if distances.iter().all(|&d| d <= EPS) {
            return Ok(self.clone());
        }
        if distances.iter().all(|&d| d >= -EPS) {
            return Err("Clip removes the whole brush".into());
        }
        cut.id = self
            .faces
            .iter()
            .map(|f| f.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("Face identity exhausted")?;
        let mut triangles = vec![];
        for (&t, f) in self.topology.iter().zip(&self.faces) {
            let mut ring = vec![];
            for i in 0..3 {
                let a = t[i];
                let b = t[(i + 1) % 3];
                let da = dot(cut.n, a) - cut.d;
                let db = dot(cut.n, b) - cut.d;
                if da <= EPS {
                    ring.push(a);
                }
                if (da < -EPS && db > EPS) || (da > EPS && db < -EPS) {
                    ring.push(add(a, mul(sub(b, a), da / (da - db))));
                }
            }
            ring.dedup_by(|a, b| same(*a, *b));
            if ring.len() > 1 && same(ring[0], *ring.last().unwrap()) {
                ring.pop();
            }
            if ring.len() >= 3 {
                for t in triangulate(&ring, f.n)? {
                    triangles.push((t, f.clone()));
                }
            }
        }
        // Existing surface edges cancel in pairs. The remaining reversed edges
        // form the cap boundary, including collinear intersections on split faces.
        let mut boundary: Vec<(V, V)> = vec![];
        for (t, _) in &triangles {
            for i in 0..3 {
                let a = t[i];
                let b = t[(i + 1) % 3];
                if let Some(j) = boundary.iter().position(|&(c, d)| same(a, d) && same(b, c)) {
                    boundary.swap_remove(j);
                } else {
                    boundary.push((a, b));
                }
            }
        }
        while let Some((a, b)) = boundary.pop() {
            let mut ring = vec![b, a];
            while !same(*ring.last().unwrap(), ring[0]) {
                let end = *ring.last().unwrap();
                let j = boundary
                    .iter()
                    .position(|&(_, d)| same(d, end))
                    .ok_or("Clip boundary is not a closed loop")?;
                let (c, _) = boundary.swap_remove(j);
                ring.push(c);
                if ring.len() > 1536 {
                    return Err("Clip boundary limit exceeded".into());
                }
            }
            ring.pop();
            for t in triangulate(&ring, cut.n)? {
                triangles.push((t, cut.clone()));
            }
        }
        self.with_surface(triangles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn index(b: &Brush, p: V) -> usize {
        b.corners()
            .unwrap()
            .iter()
            .position(|c| same(c.point, p))
            .unwrap()
    }
    fn unchanged_except(before: &Brush, after: &Brush, selected: &[usize], delta: V) {
        let a = before.corners().unwrap();
        let b = after.corners().unwrap();
        assert_eq!(a.len(), b.len());
        for (i, c) in a.iter().enumerate() {
            let p = if selected.contains(&i) {
                add(c.point, delta)
            } else {
                c.point
            };
            assert!(b.iter().any(|c| same(c.point, p)), "Missing vertex {p:?}");
        }
    }
    #[test]
    fn connected_multiple_splices_and_group_move_keep_the_remaining_points_fixed() {
        let b = Brush::cuboid(1, [-1.; 3], [1.; 3], "m")
            .splice_edge([0., 1., -1.])
            .unwrap();
        let b = b
            .move_corners(&[index(&b, [1., 1., -1.])], [0., 0.5, 0.])
            .unwrap();
        let b = b.splice_edge([-0.5, 1., -1.]).unwrap();
        assert_eq!(b.corners().unwrap().len(), 10);
        let selected = [index(&b, [0., 1., -1.]), index(&b, [-0.5, 1., -1.])];
        let moved = b.move_corners(&selected, [0., -0.25, 0.]).unwrap();
        unchanged_except(&b, &moved, &selected, [0., -0.25, 0.]);
        let material = &b.faces[0].material;
        assert!(moved.faces.iter().all(|f| &f.material == material));
        let cutter = Brush::cuboid(2, [0.5, -2., -2.], [2., 2., 2.], "cut");
        let mut document = Document::empty();
        let id = document.insert(moved);
        // This cut crosses sloped triangle edges off the architecture lattice.
        assert!(document.cut(&[id], &cutter, "cut").is_err());
        document.brushes[0].class = Classification::Prop;
        let (cut, _) = document.cut(&[id], &cutter, "cut").unwrap();
        cut.validate_authoring().unwrap();
        assert!(
            cut.brushes
                .iter()
                .flat_map(|b| b.corners().unwrap())
                .all(|c| c.point[0] <= 0.5 + EPS)
        );
    }
    #[test]
    fn connected_crossing_faces_are_detected_without_rejecting_shared_edges() {
        let a = [[0., 0., 0.], [2., 0., 0.], [0., 2., 0.]];
        assert!(!surfaces_cross(
            a,
            [[2., 0., 0.], [2., 2., 0.], [0., 2., 0.]]
        ));
        assert!(!surfaces_cross(
            a,
            [[2., 0., 0.], [0., 0., 0.], [0., 0., 2.]]
        ));
        assert!(surfaces_cross(
            a,
            [[0.5, 0.5, -1.], [0.5, 0.5, 1.], [1.5, 0.5, 0.]]
        ));
        assert!(surfaces_cross(
            a,
            [[0.25, 0.25, 0.], [1., 0.25, 0.], [0.25, 1., 0.]]
        ));
    }
    #[test]
    fn connected_splice_keeps_all_other_vertices_when_old_corner_moves() {
        let b = Brush::cuboid(1, [-1.; 3], [1.; 3], "m")
            .splice_edge([0., 1., -1.])
            .unwrap();
        for delta in [[0.5, 0.5, -0.5], [-0.5, -0.5, 0.5], [0., 0.5, 0.]] {
            let selected = [index(&b, [1., 1., -1.])];
            let edited = b.move_corners(&selected, delta).unwrap();
            unchanged_except(&b, &edited, &selected, delta);
            assert!(!edited.topology.is_empty());
            let selected = [index(&edited, [0., 1., -1.])];
            let again = edited.move_corners(&selected, [0., -0.25, 0.25]).unwrap();
            unchanged_except(&edited, &again, &selected, [0., -0.25, 0.25]);
            let mut d = Document::empty();
            d.insert(again);
            d.validate_authoring().unwrap();
        }
    }
    #[test]
    fn connected_splice_surface_roundtrip_clip_transform_and_collision() {
        let b = Brush::cuboid(1, [-2.; 3], [2.; 3], "m")
            .splice_edge([0., 2., -2.])
            .unwrap();
        let edited = b
            .move_corners(&[index(&b, [0., 2., -2.])], [0., -1., 1.])
            .unwrap();
        let mut d = Document::empty();
        d.insert(edited.clone());
        let t = vec![crate::scene::Texture {
            name: "m".into(),
            image: crate::loader::texture::Texture::from_rgba8("m", 1, 1, vec![0, 0, 0, 255])
                .unwrap(),
        }];
        let encoded = d.encode().unwrap();
        assert!(encoded.starts_with("BELLA_BRUSH 4\n"));
        assert_eq!(Document::decode(&encoded, &t).unwrap().0, d);
        assert_eq!(d.scene(&t).batches[0].tris.len(), edited.topology.len());
        assert!(!d.clear_at([0., 0., 0.]));
        assert!(d.clear_at([10.; 3]));
        // The ray must hit the actual recessed surface, rather than its old hull.
        let hit = edited.ray([0., 1.75, -4.], [0., 0., 1.]).unwrap();
        assert!(hit.0 > 2.25, "{hit:?}");
        for (n, dist) in [([1., 0., 0.], 0.), ([0., 1., 0.], 0.), ([0., 0., 1.], 0.)] {
            let clipped = edited.clip(Face::new(0, n, dist, "m")).unwrap();
            clipped.polygons().unwrap();
            assert!(
                clipped
                    .corners()
                    .unwrap()
                    .iter()
                    .all(|c| dot(n, c.point) <= dist + EPS)
            );
        }
        let mut transformed = edited.clone();
        transformed
            .transform([4., 0., 0.], [1.; 3], 1, 90., [0.; 3])
            .unwrap();
        assert_eq!(
            transformed.corners().unwrap().len(),
            edited.corners().unwrap().len()
        );
        let vertex = index(&edited, [0., 1., -1.]);
        let collapsed = sub([-2., 2., -2.], [0., 1., -1.]);
        assert!(edited.move_corners(&[vertex], collapsed).is_err());
        let offgrid = edited.move_corners(&[vertex], [0.01, 0., 0.]).unwrap();
        assert!(Grid::default().brush(&offgrid).is_err());
    }
}

#[cfg(test)]
mod solid_tests {
    use super::*;
    #[test]
    fn connected_concave_collision_matches_surface_and_leaves_notch_open() {
        let b = Brush::cuboid(1, [-8.; 3], [8.; 3], "m")
            .splice_edge([0., 8., -8.])
            .unwrap();
        let i = b
            .corners()
            .unwrap()
            .iter()
            .position(|c| same(c.point, [0., 8., -8.]))
            .unwrap();
        let mesh = b.move_corners(&[i], [0., -4., 4.]).unwrap();
        let cells = mesh.collision_cells();
        let direction = unit([1., 0.371, 0.217]);
        for x in -3..=3 {
            for y in -3..=3 {
                for z in -3..=3 {
                    let p = [
                        x as f64 * 3. + 0.137,
                        y as f64 * 3. + 0.251,
                        z as f64 * 3. + 0.419,
                    ];
                    let mut hits: Vec<_> = mesh
                        .topology
                        .iter()
                        .filter_map(|&t| triangle_hit(t, p, direction))
                        .collect();
                    hits.sort_by(f64::total_cmp);
                    hits.dedup_by(|a, b| (*a - *b).abs() < EPS);
                    let inside = cells
                        .iter()
                        .any(|cell| cell.iter().all(|&(n, d)| dot(n, p) < d));
                    assert_eq!(inside, hits.len() % 2 == 1, "{p:?}");
                }
            }
        }
        let mut doc = Document::empty();
        doc.insert(mesh);
        assert!(
            doc.clear_at([0., 7., -7.]),
            "Recess must remain empty for the preview body"
        );
        assert!(!doc.clear_at([0., 0., 0.]));
        let path = doc.walk([0., 7., -10.], [0., 0., 0.07]);
        assert!(path[2] > -10.);
    }
}
