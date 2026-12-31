//! Solids use convex half spaces (n.p <= d) or a connected, vertex-edited surface.
//! Rendering, picking and collision derive from the same authoritative geometry.
use crate::{
    geometry::{Mesh, Triangle},
    math::{vec2::Vec2, vec3::Vec3},
    scene::{Scene, Texture},
};
pub type V = [f64; 3];
pub const LIMIT: f64 = 4096.;
pub const MAX_BRUSHES: usize = 2048;
pub const EPS: f64 = 0.00001;
pub fn add(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] + b[i])
}
pub fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
pub fn mul(a: V, b: f64) -> V {
    a.map(|x| x * b)
}
pub fn dot(a: V, b: V) -> f64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
pub fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn unit(a: V) -> V {
    mul(a, 1. / dot(a, a).sqrt())
}
pub fn vec(a: V) -> Vec3 {
    Vec3::point(a[0] as f32, a[1] as f32, a[2] as f32)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Mapping {
    pub offset: [f64; 2],
    pub scale: [f64; 2],
    pub rotation: f64,
}
impl Default for Mapping {
    fn default() -> Self {
        Self {
            offset: [0.; 2],
            scale: [1.; 2],
            rotation: 0.,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub id: u64,
    pub n: V,
    pub d: f64,
    pub material: String,
    pub mapping: Mapping,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Brush {
    pub class: Classification,
    pub id: u64,
    pub faces: Vec<Face>,
    /// Additional editable points on convex edges; planes remain authoritative.
    pub edge_points: Vec<V>,
    /// Connected surface triangles, paired with faces, for vertex-deformed solids.
    pub topology: Vec<[V; 3]>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    pub grid: Grid,
    pub groups: Vec<Group>,
    pub next_group: u64,
    pub next_id: u64,
    pub spawn: V,
    pub brushes: Vec<Brush>,
}
#[derive(Clone, Debug)]
pub struct Polygon {
    pub face: usize,
    pub points: Vec<V>,
}
impl Face {
    pub fn new(id: u64, n: V, d: f64, material: &str) -> Self {
        let len = dot(n, n).sqrt();
        Self {
            id,
            n: mul(n, 1. / len),
            d: d / len,
            material: material.into(),
            mapping: Mapping::default(),
        }
    }
    /// Linear planar coordinates, before the per-face texture offset.
    fn projected_uv(&self, p: V) -> [f64; 2] {
        let a = self.n.map(f64::abs);
        let (u, v) = if a[1] >= a[0] && a[1] >= a[2] {
            (p[0], p[2])
        } else if a[0] >= a[2] {
            (p[2], -p[1])
        } else {
            (p[0], -p[1])
        };
        let (s, c) = self.mapping.rotation.to_radians().sin_cos();
        [
            (u * c - v * s) / 2. / self.mapping.scale[0],
            (u * s + v * c) / 2. / self.mapping.scale[1],
        ]
    }
    /// One repeat per two world units by default; translations carry the texture.
    pub fn uv(&self, p: V) -> Vec2 {
        let uv = self.projected_uv(p);
        Vec2 {
            u: (uv[0] + self.mapping.offset[0]) as f32,
            v: (uv[1] + self.mapping.offset[1]) as f32,
            w: 1.,
        }
    }
}
impl Brush {
    pub fn cuboid(id: u64, lo: V, hi: V, material: &str) -> Self {
        let mut faces = vec![];
        for i in 0..3 {
            for sign in [-1., 1.] {
                let mut n = [0.; 3];
                n[i] = sign;
                faces.push(Face::new(
                    faces.len() as u64 + 1,
                    n,
                    if sign < 0. { -lo[i] } else { hi[i] },
                    material,
                ));
            }
        }
        Self {
            id,
            faces,
            edge_points: vec![],
            topology: vec![],
            class: Classification::Architectural,
        }
    }
    pub fn polygons(&self) -> Result<Vec<Polygon>, String> {
        if !(4..=if self.topology.is_empty() { 32 } else { 512 }).contains(&self.faces.len()) {
            return Err("A brush needs 4..32 planes".into());
        }
        for f in &self.faces {
            if !f.n.into_iter().chain([f.d]).all(f64::is_finite)
                || (dot(f.n, f.n) - 1.).abs() > EPS
                || f.d.abs() > LIMIT * 2.
            {
                return Err("Invalid brush plane".into());
            }
            if f.material.is_empty()
                || f.material.len() > 240
                || f.material.chars().any(char::is_whitespace)
                || !f
                    .mapping
                    .offset
                    .into_iter()
                    .chain(f.mapping.scale)
                    .chain([f.mapping.rotation])
                    .all(|x| x.is_finite() && x.abs() <= 65536.)
                || f.mapping.scale.iter().any(|x| x.abs() < 0.001)
            {
                return Err("Invalid material or texture mapping".into());
            }
        }
        if !self.topology.is_empty() {
            return self.surface_polygons();
        }
        self.validate_edge_points()?;
        let mut vertices: Vec<V> = vec![];
        for i in 0..self.faces.len() {
            for j in i + 1..self.faces.len() {
                for k in j + 1..self.faces.len() {
                    let (a, b, c) = (&self.faces[i], &self.faces[j], &self.faces[k]);
                    let det = dot(a.n, cross(b.n, c.n));
                    if det.abs() < 1e-9 {
                        continue;
                    }
                    let p = mul(
                        add(
                            add(mul(cross(b.n, c.n), a.d), mul(cross(c.n, a.n), b.d)),
                            mul(cross(a.n, b.n), c.d),
                        ),
                        1. / det,
                    );
                    if self.faces.iter().all(|f| dot(f.n, p) <= f.d + EPS)
                        && !vertices
                            .iter()
                            .any(|q| dot(sub(*q, p), sub(*q, p)) < EPS * EPS)
                    {
                        vertices.push(p)
                    }
                }
            }
        }
        if vertices.len() < 4
            || vertices
                .iter()
                .flatten()
                .any(|x| !x.is_finite() || x.abs() > LIMIT)
        {
            return Err("Empty, unbounded or out-of-range brush".into());
        }
        let mut result = vec![];
        let origin = mul(
            vertices.iter().fold([0.; 3], |a, p| add(a, *p)),
            1. / vertices.len() as f64,
        );
        let mut volume = 0.;
        for (i, f) in self.faces.iter().enumerate() {
            let mut points: Vec<V> = vertices
                .iter()
                .copied()
                .filter(|p| (dot(f.n, *p) - f.d).abs() < EPS * 4.)
                .collect();
            if points.len() < 3 {
                return Err("Redundant or degenerate face; clip must remove unused planes".into());
            }
            let center = mul(
                points.iter().fold([0.; 3], |a, p| add(a, *p)),
                1. / points.len() as f64,
            );
            let u = unit(sub(points[0], center));
            let v = cross(f.n, u);
            points.sort_by(|a, b| {
                let a = sub(*a, center);
                let b = sub(*b, center);
                dot(a, v)
                    .atan2(dot(a, u))
                    .total_cmp(&dot(b, v).atan2(dot(b, u)))
            });
            let mut area = 0.;
            for j in 1..points.len() - 1 {
                let normal = cross(sub(points[j], points[0]), sub(points[j + 1], points[0]));
                area += dot(normal, f.n) / 2.;
                volume += dot(
                    sub(points[0], origin),
                    cross(sub(points[j], origin), sub(points[j + 1], origin)),
                ) / 6.;
            }
            if area < EPS {
                return Err("Degenerate face".into());
            }
            result.push(Polygon { face: i, points });
        }
        // A bounded solid is a closed two-manifold: each polygon edge belongs to two faces.
        // This also rejects duplicate planes and unbounded half-space intersections.
        for poly in &result {
            for i in 0..poly.points.len() {
                let (a, b) = (poly.points[i], poly.points[(i + 1) % poly.points.len()]);
                let count = result
                    .iter()
                    .flat_map(|p| {
                        (0..p.points.len())
                            .map(move |j| (p.points[j], p.points[(j + 1) % p.points.len()]))
                    })
                    .filter(|(c, d)| {
                        let same = |x: V, y: V| dot(sub(x, y), sub(x, y)) < EPS * EPS * 16.;
                        (same(a, *c) && same(b, *d)) || (same(a, *d) && same(b, *c))
                    })
                    .count();
                if count != 2 {
                    return Err("Brush is not closed, or has duplicate planes".into());
                }
            }
        }
        if volume < 0.0001 {
            return Err("Brush volume must exceed 0.0001".into());
        }
        Ok(result)
    }
    pub fn bounds(&self) -> Result<(V, V), String> {
        let polys = self.polygons()?;
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in polys.iter().flat_map(|p| &p.points) {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        Ok((lo, hi))
    }
    pub fn clip(&self, mut plane: Face) -> Result<Self, String> {
        if !self.topology.is_empty() {
            return self.clip_surface(plane);
        }
        let vertices: Vec<V> = self
            .polygons()?
            .into_iter()
            .flat_map(|p| p.points)
            .collect();
        if vertices.iter().all(|p| dot(plane.n, *p) <= plane.d + EPS) {
            return Ok(self.clone());
        }
        if vertices.iter().all(|p| dot(plane.n, *p) >= plane.d - EPS) {
            return Err("Clip removes the whole brush".into());
        }
        plane.id = self
            .faces
            .iter()
            .map(|f| f.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("Face identity exhausted")?;
        let mut b = self.clone();
        b.faces.push(plane);
        // A valid clipping plane may completely remove old faces; discard those analytically.
        let all = b.faces.clone();
        let mut vertices: Vec<V> = vec![];
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                for k in j + 1..all.len() {
                    let (a, c, d) = (&all[i], &all[j], &all[k]);
                    let det = dot(a.n, cross(c.n, d.n));
                    if det.abs() < 1e-9 {
                        continue;
                    }
                    let p = mul(
                        add(
                            add(mul(cross(c.n, d.n), a.d), mul(cross(d.n, a.n), c.d)),
                            mul(cross(a.n, c.n), d.d),
                        ),
                        1. / det,
                    );
                    if all.iter().all(|f| dot(f.n, p) <= f.d + EPS)
                        && !vertices
                            .iter()
                            .any(|q| dot(sub(*q, p), sub(*q, p)) < EPS * EPS)
                    {
                        vertices.push(p)
                    }
                }
            }
        }
        b.faces.retain(|f| {
            let points: Vec<_> = vertices
                .iter()
                .filter(|p| (dot(f.n, **p) - f.d).abs() < EPS * 4.)
                .collect();
            if points.len() < 3 {
                return false;
            }
            (1..points.len()).any(|i| {
                (i + 1..points.len()).any(|j| {
                    let n = cross(sub(*points[i], *points[0]), sub(*points[j], *points[0]));
                    dot(n, n) > EPS * EPS
                })
            })
        });
        b.retain_edge_points();
        b.polygons()?;
        Ok(b)
    }

    pub fn transform(
        &mut self,
        translation: V,
        scale: V,
        axis: usize,
        degrees: f64,
        pivot: V,
    ) -> Result<(), String> {
        if scale.iter().any(|s| !s.is_finite() || *s < 0.001) {
            return Err("Scale must be positive".into());
        }
        let (s, c) = degrees.to_radians().sin_cos();
        let rotate = |mut p: V| {
            let a = (axis + 1) % 3;
            let b = (axis + 2) % 3;
            let (x, y) = (p[a], p[b]);
            p[a] = x * c - y * s;
            p[b] = x * s + y * c;
            p
        };
        for p in self.topology.iter_mut().flatten() {
            *p = add(
                add(
                    rotate(std::array::from_fn(|i| (p[i] - pivot[i]) * scale[i])),
                    pivot,
                ),
                translation,
            );
        }
        for p in &mut self.edge_points {
            *p = add(
                add(
                    rotate(std::array::from_fn(|i| (p[i] - pivot[i]) * scale[i])),
                    pivot,
                ),
                translation,
            );
        }
        for f in &mut self.faces {
            let point = mul(f.n, f.d);
            let point = add(
                add(
                    rotate(std::array::from_fn(|i| (point[i] - pivot[i]) * scale[i])),
                    pivot,
                ),
                translation,
            );
            let normal = rotate(std::array::from_fn(|i| f.n[i] / scale[i]));
            f.n = unit(normal);
            f.d = dot(f.n, point);
            if translation != [0.; 3] {
                let shift = f.projected_uv(translation);
                for (offset, delta) in f.mapping.offset.iter_mut().zip(shift) {
                    *offset -= delta;
                }
            }
        }
        self.polygons().map(|_| ())
    }
    pub fn ray(&self, origin: V, dir: V) -> Option<(f64, usize)> {
        if !self.topology.is_empty() {
            return self.surface_ray(origin, dir);
        }
        let (mut near, mut far, mut face) = (0., f64::INFINITY, 0);
        for (i, f) in self.faces.iter().enumerate() {
            let denom = dot(f.n, dir);
            let d = f.d - dot(f.n, origin);
            if denom.abs() < 1e-10 {
                if d < 0. {
                    return None;
                }
                continue;
            }
            let t = d / denom;
            if denom < 0. {
                if t > near {
                    near = t;
                    face = i
                }
            } else {
                far = far.min(t)
            }
            if near > far {
                return None;
            }
        }
        if far < 0. { None } else { Some((near, face)) }
    }
}
impl Document {
    pub fn empty() -> Self {
        Self {
            grid: Grid::default(),
            groups: vec![],
            next_group: 1,
            next_id: 1,
            spawn: [0., 1.7, 0.],
            brushes: vec![],
        }
    }
    pub fn insert(&mut self, mut b: Brush) -> u64 {
        b.id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let id = b.id;
        self.brushes.push(b);
        id
    }
    pub fn validate(&self) -> Result<(), String> {
        self.validate_metadata()?;
        if self.next_id == 0
            || self.next_id > u64::MAX - MAX_BRUSHES as u64
            || self.brushes.len() > MAX_BRUSHES
            || self.spawn.iter().any(|x| !x.is_finite() || x.abs() > LIMIT)
        {
            return Err("Document limit: 2048 brushes, coordinates +/-4096".into());
        }
        let mut ids = std::collections::HashSet::new();
        for b in &self.brushes {
            if b.id == 0 || b.id >= self.next_id || !ids.insert(b.id) {
                return Err("Invalid/duplicate brush identity".into());
            }
            let mut face_ids = std::collections::HashSet::new();
            if b.faces.iter().any(|f| f.id == 0 || !face_ids.insert(f.id)) {
                return Err("Invalid/duplicate face identity".into());
            }
            b.polygons().map_err(|e| format!("Brush {}: {e}", b.id))?;
        }
        Ok(())
    }
    pub fn scene(&self, textures: &[Texture]) -> Scene {
        let mut batches: Vec<Mesh> = textures.iter().map(|_| Mesh { tris: vec![] }).collect();
        for b in &self.brushes {
            if let Ok(polys) = b.polygons() {
                for poly in polys {
                    let f = &b.faces[poly.face];
                    let Some(m) = textures.iter().position(|t| t.name == f.material) else {
                        continue;
                    };
                    for i in 1..poly.points.len() - 1 {
                        let points = [poly.points[0], poly.points[i], poly.points[i + 1]];
                        batches[m].tris.push(Triangle {
                            p: points.map(vec),
                            uv: points.map(|p| f.uv(p)),
                            ..Default::default()
                        });
                    }
                }
            }
        }
        Scene {
            batches,
            repeat: true,
        }
    }
    pub fn from_legacy(level: &crate::level::Level, textures: &[Texture]) -> Self {
        let mut d = Self::empty();
        let p = level.spawn_position();
        d.spawn = [p.x as f64, p.y as f64, p.z as f64];
        for (i, c) in level.cells.iter().enumerate() {
            let x = (i % crate::level::GRID) as f64 * 2.;
            let z = (i / crate::level::GRID) as f64 * 2.;
            if let Some(m) = c.floor {
                d.insert(Brush::cuboid(
                    0,
                    [x, -0.25, z],
                    [x + 2., 0., z + 2.],
                    &textures[m].name,
                ));
            }
            if let Some(m) = c.wall {
                d.insert(Brush::cuboid(
                    0,
                    [x, 0., z],
                    [x + 2., 3., z + 2.],
                    &textures[m].name,
                ));
            }
        }
        d
    }
}

mod surface;
mod vertex;

mod walk;

pub mod grid;
pub use grid::{Classification, Grid, Group};
pub mod csg;
pub mod modeling;
