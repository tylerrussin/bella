//! Plane frames and bounded global-lattice candidates, independent of camera input.
use crate::brush::*;
#[derive(Clone, Debug)]
pub struct Workplane {
    pub origin: V,
    pub u: V,
    pub v: V,
    pub n: V,
    pub source: Option<(u64, u64)>,
    pub detached: bool,
    pub region: Option<Vec<V>>,
    pub regions: Vec<Vec<V>>,
    pub region_edges: Vec<(V, V)>,
}
impl Workplane {
    pub fn world(axis: usize, offset: f64) -> Self {
        let mut n = [0.; 3];
        n[axis] = 1.;
        let mut origin = [0.; 3];
        origin[axis] = offset;
        let mut u = [0.; 3];
        u[if axis == 0 { 2 } else { 0 }] = 1.;
        let v = cross(n, u);
        Self {
            origin,
            u,
            v,
            n,
            source: None,
            detached: false,
            region: None,
            regions: vec![],
            region_edges: vec![],
        }
    }
    pub fn face(b: &Brush, id: u64) -> Result<Self, String> {
        let f = b
            .faces
            .iter()
            .find(|f| f.id == id)
            .ok_or("Select a source face")?;
        let polygon = b
            .polygons()?
            .into_iter()
            .find(|p| b.faces[p.face].id == id)
            .ok_or("Face disappeared")?;
        let origin = polygon
            .points
            .iter()
            .min_by(|a, b| {
                a[0].total_cmp(&b[0])
                    .then(a[1].total_cmp(&b[1]))
                    .then(a[2].total_cmp(&b[2]))
            })
            .copied()
            .unwrap();
        let axis = (0..3)
            .min_by(|a, b| f.n[*a].abs().total_cmp(&f.n[*b].abs()))
            .unwrap();
        let mut reference = [0.; 3];
        reference[axis] = 1.;
        let u = unit(sub(reference, mul(f.n, dot(reference, f.n))));
        let v = cross(f.n, u);
        Ok(Self {
            origin,
            u,
            v,
            n: f.n,
            source: Some((b.id, id)),
            detached: false,
            region_edges: (0..polygon.points.len())
                .map(|i| {
                    (
                        polygon.points[i],
                        polygon.points[(i + 1) % polygon.points.len()],
                    )
                })
                .collect(),
            regions: vec![polygon.points.clone()],
            region: Some(polygon.points),
        })
    }
    pub fn point(&self, u: f64, v: f64) -> V {
        add(self.origin, add(mul(self.u, u), mul(self.v, v)))
    }
    pub fn local(&self, p: V) -> [f64; 2] {
        let d = sub(p, self.origin);
        [dot(d, self.u), dot(d, self.v)]
    }
    pub fn hit(&self, o: V, d: V) -> Option<V> {
        let denom = dot(self.n, d);
        if denom.abs() < 1e-8 {
            return None;
        }
        let t = dot(self.n, sub(self.origin, o)) / denom;
        if !t.is_finite() || t < 0. {
            None
        } else {
            Some(add(o, mul(d, t)))
        }
    }
    pub fn compatible(&self, g: &Grid, p: V) -> bool {
        g.contains(p) && (dot(self.n, sub(p, self.origin))).abs() < 1e-7
    }
    pub(super) fn grid_axes(&self) -> (usize, usize, usize) {
        let axis = (0..3)
            .max_by(|a, b| self.n[*a].abs().total_cmp(&self.n[*b].abs()))
            .unwrap();
        (axis, (axis + 1) % 3, (axis + 2) % 3)
    }
    pub(super) fn solve_grid_point(&self, mut p: V, axis: usize) -> V {
        p[axis] = self.origin[axis]
            - (0..3)
                .filter(|&i| i != axis)
                .map(|i| self.n[i] * (p[i] - self.origin[i]))
                .sum::<f64>()
                / self.n[axis];
        p
    }
    /// Props can use an arbitrary plane while retaining world-aligned free axes.
    pub fn projected_snap(&self, g: &Grid, mut p: V, increment: f64) -> V {
        let (axis, a, b) = self.grid_axes();
        p[a] = g.snap_coordinate(p[a], a, increment);
        p[b] = g.snap_coordinate(p[b], b, increment);
        self.solve_grid_point(p, axis)
    }
    pub fn snapped(&self, g: &Grid, p: V, increment: f64) -> Option<V> {
        self.candidates(g, p, increment, increment * 1.5, false)
            .into_iter()
            .next()
    }
    pub fn grid_lines(&self, g: &Grid, focus: V, increment: f64, count: i32) -> Vec<(V, V)> {
        let (axis, a, b) = self.grid_axes();
        let mut center = focus;
        center[a] = g.snap_coordinate(focus[a], a, increment);
        center[b] = g.snap_coordinate(focus[b], b, increment);
        let mut lines = vec![];
        for i in -count..=count {
            for (fixed, varying) in [(a, b), (b, a)] {
                let mut start = center;
                let mut end = center;
                start[fixed] += i as f64 * increment;
                end[fixed] = start[fixed];
                start[varying] -= count as f64 * increment;
                end[varying] += count as f64 * increment;
                lines.push((
                    self.solve_grid_point(start, axis),
                    self.solve_grid_point(end, axis),
                ));
            }
        }
        lines
    }
    /// At most 17*17 solves per event; free axes use the global active increment.
    pub fn candidates(
        &self,
        g: &Grid,
        p: V,
        increment: f64,
        radius: f64,
        restricted: bool,
    ) -> Vec<V> {
        let (axis, a, b) = self.grid_axes();
        let step = g.increment(increment);
        let mut result = vec![];
        for i in -8..=8 {
            for j in -8..=8 {
                let mut q = p;
                q[a] = g.snap_coordinate(p[a], a, step) + i as f64 * step;
                q[b] = g.snap_coordinate(p[b], b, step) + j as f64 * step;
                q = self.solve_grid_point(q, axis);
                if self.compatible(g, q)
                    && dot(sub(q, p), sub(q, p)) <= radius * radius
                    && (!restricted || self.in_region(q))
                {
                    result.push(q);
                }
            }
        }
        for region in &self.regions {
            for q in region {
                if self.compatible(g, *q)
                    && [a, b]
                        .iter()
                        .all(|&i| (g.snap_coordinate(q[i], i, step) - q[i]).abs() < 1e-7)
                    && dot(sub(*q, p), sub(*q, p)) <= radius * radius
                {
                    result.push(*q);
                }
            }
        }
        result.sort_by(|a, b| {
            dot(sub(*a, p), sub(*a, p))
                .total_cmp(&dot(sub(*b, p), sub(*b, p)))
                .then(a[0].total_cmp(&b[0]))
                .then(a[1].total_cmp(&b[1]))
                .then(a[2].total_cmp(&b[2]))
        });
        result.dedup();
        result
    }
    fn in_region(&self, p: V) -> bool {
        self.regions.is_empty()
            || self.regions.iter().any(|points| {
                (0..points.len()).all(|i| {
                    dot(
                        cross(
                            sub(points[(i + 1) % points.len()], points[i]),
                            sub(p, points[i]),
                        ),
                        self.n,
                    ) >= -EPS
                })
            })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brush_workplane_slope_sparse_and_parallel() {
        let g = Grid::default();
        let mut p = Workplane::world(1, 0.);
        p.n = unit([0., 1., -1.]);
        p.u = [1., 0., 0.];
        p.v = cross(p.n, p.u);
        let points = p.candidates(&g, [0.04, 0.1, 0.1], g.spacing, 0.2, false);
        assert!(!points.is_empty());
        assert!(points.iter().all(|q| p.compatible(&g, *q)));
        assert!(p.hit([0.; 3], [1., 0., 0.]).is_none());
        let offset = Workplane::world(1, 0.01);
        assert!(
            offset
                .candidates(&g, [0., 0.01, 0.], g.spacing, 1., false)
                .is_empty()
        );
    }
}
