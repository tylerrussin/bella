//! Light, screen-distance drawing inferences. Authoring-lattice rules still apply.
use super::*;
use workplane::Workplane;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ReferenceKind {
    Corner,
    Midpoint,
}
#[derive(Clone, Copy)]
pub(super) struct Reference {
    pub point: V,
    pub kind: ReferenceKind,
}
#[derive(Clone, Copy)]
pub(super) struct Guide {
    pub axis: usize,
    pub source: Reference,
}
#[derive(Default)]
pub(super) struct Inference {
    pub point: Option<V>,
    pub marker: Option<(Reference, bool)>,
    pub guides: Vec<Guide>,
    pub size: Option<drawing_size::SizeInference>,
}
#[derive(Clone, Copy)]
struct AxisCandidate {
    guide: Guide,
    distance: f64,
    proximity: f64,
}
fn same(a: V, b: V) -> bool {
    dot(sub(a, b), sub(a, b)) < 1e-14
}
fn on_plane(plane: &Workplane, p: V) -> bool {
    dot(plane.n, sub(p, plane.origin)).abs() < 1e-7
}
fn unique(mut refs: Vec<Reference>) -> Vec<Reference> {
    refs.sort_by(|a, b| {
        a.point[0]
            .total_cmp(&b.point[0])
            .then(a.point[1].total_cmp(&b.point[1]))
            .then(a.point[2].total_cmp(&b.point[2]))
            .then(a.kind.cmp(&b.kind))
    });
    refs.dedup_by(|a, b| same(a.point, b.point));
    refs
}
fn outline_references(points: &[V], closed: bool, out: &mut Vec<Reference>) {
    out.extend(points.iter().map(|p| Reference {
        point: *p,
        kind: ReferenceKind::Corner,
    }));
    let count = if closed {
        points.len()
    } else {
        points.len().saturating_sub(1)
    };
    for i in 0..count {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        if !same(a, b) {
            out.push(Reference {
                point: mul(add(a, b), 0.5),
                kind: ReferenceKind::Midpoint,
            });
        }
    }
}
impl BrushEditor {
    fn mesh_draw_references(&self, plane: &Workplane) -> Vec<Reference> {
        let mut refs = vec![];
        let cached = self.cache_doc.as_ref() == Some(&self.doc);
        for (index, brush) in self.doc.brushes.iter().enumerate() {
            let owned;
            let polygons = if cached {
                &self.polygons[index]
            } else {
                owned = brush.polygons().unwrap_or_default();
                &owned
            };
            let mut vertices: Vec<_> = polygons
                .iter()
                .flat_map(|p| p.points.iter().copied())
                .chain(brush.edge_points.iter().copied())
                .filter(|p| on_plane(plane, *p))
                .collect();
            vertices.sort_by(|a, b| {
                a[0].total_cmp(&b[0])
                    .then(a[1].total_cmp(&b[1]))
                    .then(a[2].total_cmp(&b[2]))
            });
            vertices.dedup_by(|a, b| same(*a, *b));
            refs.extend(vertices.iter().map(|p| Reference {
                point: *p,
                kind: ReferenceKind::Corner,
            }));
            for polygon in polygons {
                for i in 0..polygon.points.len() {
                    let (a, b) = (
                        polygon.points[i],
                        polygon.points[(i + 1) % polygon.points.len()],
                    );
                    if !on_plane(plane, a) || !on_plane(plane, b) {
                        continue;
                    }
                    let d = sub(b, a);
                    let length = dot(d, d);
                    if length < 1e-14 {
                        continue;
                    }
                    // A splice creates two real segments, each with its own midpoint.
                    let mut splits: Vec<_> = vertices
                        .iter()
                        .filter_map(|p| {
                            let t = dot(sub(*p, a), d) / length;
                            (t >= -1e-9 && t <= 1. + 1e-9 && same(*p, add(a, mul(d, t))))
                                .then_some((t, *p))
                        })
                        .collect();
                    splits.sort_by(|a, b| a.0.total_cmp(&b.0));
                    for pair in splits.windows(2) {
                        refs.push(Reference {
                            point: mul(add(pair[0].1, pair[1].1), 0.5),
                            kind: ReferenceKind::Midpoint,
                        });
                    }
                }
            }
        }
        unique(refs)
    }
    fn sketch_draw_references(&self, plane: &Workplane) -> Vec<Reference> {
        let mut refs = vec![];
        for (i, s) in self.model.profiles.iter().enumerate() {
            if self.model.sketch.is_some() && self.model.profile_index == Some(i) {
                continue;
            }
            if s.points.iter().all(|p| on_plane(plane, *p)) {
                outline_references(&s.points, s.closed, &mut refs);
            }
        }
        if let Some(s) = &self.model.sketch {
            outline_references(&s.points, s.closed, &mut refs);
        }
        unique(refs)
    }
    pub(super) fn draw_project(&self, p: V, v: usize, r: Rect) -> Option<(i32, i32)> {
        if v == 3 {
            self.project(p, r)
        } else {
            Some(self.screen(p, v, r))
        }
    }
    pub(super) fn draw_distance(&self, p: V, v: usize, r: Rect) -> Option<f64> {
        let q = self.draw_project(p, v, r)?;
        Some(
            (q.0 as f64 - self.pointer.0 as f64).powi(2)
                + (q.1 as f64 - self.pointer.1 as f64).powi(2),
        )
    }
    pub(super) fn drawing_compatible(&self, plane: &Workplane, p: V) -> bool {
        p.iter().all(|x| x.is_finite() && x.abs() <= LIMIT)
            && on_plane(plane, p)
            && (self.model.prop || self.doc.grid.contains(p))
    }
    pub(super) fn infer_draw_point(
        &mut self,
        plane: &Workplane,
        raw: V,
        baseline: Option<V>,
        v: usize,
        r: Rect,
    ) -> Inference {
        let mut inference = self.infer_draw_alignment(plane, raw, baseline, v, r);
        self.infer_size_match(plane, raw, v, r, &mut inference);
        self.infer_square(plane, raw, v, r, &mut inference);
        inference
    }
    fn infer_draw_alignment(
        &mut self,
        plane: &Workplane,
        raw: V,
        baseline: Option<V>,
        v: usize,
        r: Rect,
    ) -> Inference {
        let mut result = Inference {
            point: baseline,
            ..Default::default()
        };
        if self.alt {
            return result;
        }
        if self.model.snap_mesh.is_none() {
            self.model.snap_mesh = Some(self.mesh_draw_references(plane));
        }
        let sketches = self.sketch_draw_references(plane);
        let refs = || {
            self.model
                .snap_mesh
                .as_ref()
                .unwrap()
                .iter()
                .chain(sketches.iter())
        };
        let uv = plane.local(raw);
        let (o, dx) = self.ray((self.pointer.0 + 9, self.pointer.1), v, r);
        let (o2, dy) = self.ray((self.pointer.0, self.pointer.1 + 9), v, r);
        let radius = [plane.hit(o, dx), plane.hit(o2, dy)]
            .into_iter()
            .flatten()
            .map(|p| dot(sub(p, raw), sub(p, raw)).sqrt())
            .fold(self.doc.grid.spacing, f64::max);
        let mut direct: Option<(f64, Reference, bool)> = None;
        if let Some(s) =
            self.model.sketch.as_ref().filter(|s| {
                !s.closed && s.kind == modeling::SketchKind::Polygon && s.points.len() >= 3
            })
        {
            let start = s.points[0];
            if let Some(distance) = self.draw_distance(start, v, r).filter(|d| *d <= 49.) {
                if self.drawing_compatible(plane, start) {
                    direct = Some((
                        distance,
                        Reference {
                            point: start,
                            kind: ReferenceKind::Corner,
                        },
                        true,
                    ));
                }
            }
        }
        for reference in refs() {
            if dot(sub(reference.point, raw), sub(reference.point, raw)) > radius * radius {
                continue;
            }
            let Some(distance) = self
                .draw_distance(reference.point, v, r)
                .filter(|d| *d <= 49.)
            else {
                continue;
            };
            let valid = self.drawing_compatible(plane, reference.point);
            if direct.as_ref().is_none_or(|(best, old, _)| {
                distance < *best || (distance == *best && reference.kind < old.kind)
            }) {
                direct = Some((distance, *reference, valid));
            }
        }
        if let Some((_, reference, valid)) = direct {
            result.marker = Some((reference, valid));
            if valid {
                result.point = Some(reference.point);
                result.guides = (0..2)
                    .map(|axis| Guide {
                        axis,
                        source: reference,
                    })
                    .collect();
            }
            // Exact points have priority over alignment to a different reference.
            if valid {
                return result;
            }
        }
        let Some(base) = baseline else {
            return result;
        };
        let base_uv = plane.local(base);
        let mut candidates: [Vec<AxisCandidate>; 2] = [vec![], vec![]];
        for reference in refs() {
            let target = plane.local(reference.point);
            for axis in 0..2 {
                let already = (base_uv[axis] - target[axis]).abs() < 1e-7;
                if !already && (uv[axis] - target[axis]).abs() > radius {
                    continue;
                }
                let mut aligned = uv;
                aligned[axis] = target[axis];
                let Some(distance) = self.draw_distance(plane.point(aligned[0], aligned[1]), v, r)
                else {
                    continue;
                };
                if !already && distance > 25. {
                    continue;
                }
                let candidate = AxisCandidate {
                    guide: Guide {
                        axis,
                        source: *reference,
                    },
                    distance: if already { 0. } else { distance },
                    proximity: (target[1 - axis] - uv[1 - axis]).abs(),
                };
                let list = &mut candidates[axis];
                if let Some(existing) = list
                    .iter_mut()
                    .find(|c| (plane.local(c.guide.source.point)[axis] - target[axis]).abs() < 1e-7)
                {
                    if candidate.proximity < existing.proximity {
                        *existing = candidate;
                    }
                } else {
                    list.push(candidate);
                }
                list.sort_by(|a, b| {
                    a.distance
                        .total_cmp(&b.distance)
                        .then(a.proximity.total_cmp(&b.proximity))
                });
                list.truncate(4);
            }
        }
        // Independent U/V references may meet at a new compatible intersection.
        for u in &candidates[0] {
            for v_ref in &candidates[1] {
                let point = plane.point(
                    plane.local(u.guide.source.point)[0],
                    plane.local(v_ref.guide.source.point)[1],
                );
                if self.drawing_compatible(plane, point) {
                    result.point = Some(point);
                    result.guides = vec![u.guide, v_ref.guide];
                    return result;
                }
            }
        }
        for axis in 0..2 {
            for candidate in &candidates[axis] {
                let mut desired = base_uv;
                desired[axis] = plane.local(candidate.guide.source.point)[axis];
                let ideal = plane.point(desired[0], desired[1]);
                let point = if self.drawing_compatible(plane, ideal) {
                    Some(ideal)
                } else {
                    plane
                        .candidates(&self.doc.grid, ideal, self.doc.grid.spacing, radius, false)
                        .into_iter()
                        .filter(|p| (plane.local(*p)[axis] - desired[axis]).abs() < 1e-7)
                        .filter(|p| self.draw_distance(*p, v, r).is_some_and(|d| d <= 81.))
                        .min_by(|a, b| {
                            self.draw_distance(*a, v, r)
                                .unwrap_or(f64::INFINITY)
                                .total_cmp(&self.draw_distance(*b, v, r).unwrap_or(f64::INFINITY))
                        })
                };
                if let Some(point) = point {
                    result.point = Some(point);
                    result.guides.push(candidate.guide);
                    return result;
                }
            }
        }
        result
    }
    pub(super) fn draw_inferences(&self, c: &mut Canvas<'_>, v: usize, r: Rect) {
        if !self.model.draw_mode || self.view_at(self.pointer).is_none() {
            return;
        }
        let (Some(s), Some(inference)) = (&self.model.sketch, &self.model.inference) else {
            return;
        };
        let Some(point) = inference.point.or(inference.marker.map(|(r, _)| r.point)) else {
            return;
        };
        let step = self.doc.grid.display_increment(self.snap, 0.25);
        let patch = self.grid_patch(&s.plane, point, step, 10);
        for guide in &inference.guides {
            let guide_patch =
                patch.guide(guide.axis, s.plane.local(guide.source.point)[guide.axis]);
            let color = if guide.axis == 0 {
                [115, 205, 255, 255]
            } else {
                [255, 195, 110, 255]
            };
            self.draw_grid_patch(c, v, r, &guide_patch, color, None);
            if let Some(p) = self
                .draw_project(guide.source.point, v, r)
                .filter(|p| r.contains(p.0, p.1))
            {
                reference_marker(c, p, guide.source.kind, 4, color, r);
            }
        }
        if let Some((reference, valid)) = inference.marker {
            if let Some(p) = self
                .draw_project(reference.point, v, r)
                .filter(|p| r.contains(p.0, p.1))
            {
                let color = if valid {
                    [120, 245, 205, 255]
                } else {
                    [255, 175, 100, 255]
                };
                reference_marker(c, p, reference.kind, 6, color, r);
                let label = match (reference.kind, valid) {
                    (ReferenceKind::Corner, true) => "POINT",
                    (ReferenceKind::Midpoint, true) => "MIDPOINT",
                    (ReferenceKind::Corner, false) => "POINT OFF GRID",
                    (ReferenceKind::Midpoint, false) => "MIDPOINT OFF GRID",
                };
                c.text(p.0 + 10, p.1 - 12, label, 1, color);
            }
        } else if !inference.guides.is_empty() {
            if let Some(p) = self
                .draw_project(point, v, r)
                .filter(|p| r.contains(p.0, p.1))
            {
                let label = if inference
                    .guides
                    .iter()
                    .any(|g| g.source.kind == ReferenceKind::Midpoint)
                {
                    "MIDPOINT ALIGN"
                } else {
                    "ALIGN"
                };
                c.text(p.0 + 10, p.1 - 12, label, 1, [150, 225, 255, 255]);
            }
        }
        if let Some(size) = &inference.size {
            self.draw_size_inference(c, v, r, point, size);
        }
        if let Some(p) = inference
            .point
            .and_then(|point| self.draw_project(point, v, r))
            .filter(|p| r.contains(p.0, p.1))
        {
            reference_marker(c, p, ReferenceKind::Corner, 4, [160, 245, 220, 255], r);
        }
    }
}
fn reference_marker(
    c: &mut Canvas<'_>,
    p: (i32, i32),
    kind: ReferenceKind,
    size: i32,
    color: [u8; 4],
    r: Rect,
) {
    let points = if kind == ReferenceKind::Corner {
        [
            (p.0 - size, p.1 - size),
            (p.0 + size, p.1 - size),
            (p.0 + size, p.1 + size),
            (p.0 - size, p.1 + size),
        ]
    } else {
        [
            (p.0, p.1 - size),
            (p.0 + size, p.1),
            (p.0, p.1 + size),
            (p.0 - size, p.1),
        ]
    };
    for i in 0..4 {
        workspace::line(c, points[i], points[(i + 1) % 4], r, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modeling::{PanelAction as A, Sketch, SketchKind};
    fn textures() -> Vec<Texture> {
        vec![Texture {
            name: "m".into(),
            image: crate::loader::texture::Texture::from_rgba8(
                "snap-test",
                1,
                1,
                vec![150, 150, 160, 255],
            )
            .unwrap(),
        }]
    }
    fn editor(view: usize) -> BrushEditor {
        let mut e = BrushEditor::new(
            Document::empty(),
            "/tmp/bella-draw-snap-unused.bbrush".into(),
            true,
        );
        e.set_model_panel(false);
        e.maximized = Some(view);
        e.center = [0.; 3];
        e.zoom = [96.; 3];
        e.camera = Camera::new(vec([0., 4., -6.]));
        e.camera.pitch = -(4f32 / 6.).atan();
        let plane = match view {
            0 | 3 => A::XZ,
            1 => A::XY,
            _ => A::ZY,
        };
        e.panel_action(plane, &textures()).unwrap();
        e
    }
    fn point(e: &BrushEditor, p: V) -> (i32, i32) {
        let (v, r) = e.views()[0];
        e.draw_project(p, v, r).unwrap()
    }
    fn hover(e: &mut BrushEditor, p: V, offset: (i32, i32)) {
        let q = point(e, p);
        let r = e.views()[0].1;
        assert!(r.contains(q.0 + offset.0, q.1 + offset.1));
        e.pointer((q.0 + offset.0, q.1 + offset.1));
    }
    fn click(e: &mut BrushEditor, p: V) {
        hover(e, p, (0, 0));
        e.mouse(winit::event::MouseButton::Left, true, false, &textures());
        e.mouse(winit::event::MouseButton::Left, false, false, &textures());
    }
    fn snapshot(e: &mut BrushEditor, name: &str) {
        if let Ok(dir) = std::env::var("BELLA_DRAW_SNAP_FRAMES") {
            let mut frame = vec![0; 800 * 600 * 4];
            e.render(&mut frame, (800, 600), &textures());
            image::save_buffer(
                format!("{dir}/{name}.png"),
                &frame,
                800,
                600,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
    fn rectangle(e: &mut BrushEditor, u: f64, v: f64, w: f64, h: f64) {
        e.panel_action(A::Rectangle, &textures()).unwrap();
        e.model.fields = [u, v, w, h].into_iter().map(|x| x.to_string()).collect();
        e.complete_sketch().unwrap();
        e.panel_action(A::Apply, &textures()).unwrap();
    }
    fn sketch(plane: &Workplane, points: &[V]) -> Sketch {
        Sketch {
            plane: plane.clone(),
            points: points.to_vec(),
            closed: true,
            hover: None,
            selected: None,
            kind: SketchKind::Polygon,
        }
    }
    fn near(a: V, b: V) {
        assert!(same(a, b), "{a:?} != {b:?}");
    }
    #[test]
    fn draw_reuses_existing_corners_for_rectangle_ends_and_polygon_segments_in_every_view() {
        for view in 0..4 {
            let mut e = editor(view);
            rectangle(&mut e, -1.9375, -1.9375, 3., 3.);
            let original = e.model.profiles[0].points.clone();
            e.panel_action(A::Rectangle, &textures()).unwrap();
            click(&mut e, original[0]);
            near(e.model.sketch.as_ref().unwrap().points[0], original[0]);
            assert!(!e.model.sketch.as_ref().unwrap().closed);
            click(&mut e, original[2]);
            assert_eq!(e.model.profiles.len(), 2);
            let current = e.model.sketch.as_ref().unwrap();
            assert!(current.closed);
            near(current.points[0], original[0]);
            near(current.points[2], original[2]);
            e.panel_action(A::Polygon, &textures()).unwrap();
            for p in [original[1], original[2], original[3], original[1]] {
                click(&mut e, p);
            }
            assert_eq!(e.model.profiles.len(), 3);
            assert!(e.model.sketch.as_ref().unwrap().closed);
            assert_eq!(e.model.sketch.as_ref().unwrap().points.len(), 3);
            assert!(e.doc.brushes.is_empty() && e.undo.is_empty());
            e.panel_action(A::Apply, &textures()).unwrap();
            click(&mut e, original[0]);
            assert!(!e.model.draw_mode);
            assert!(e.model.profile_index.is_some());
        }
    }
    #[test]
    fn alignment_is_light_uses_both_plane_axes_and_alt_immediately_returns_to_grid() {
        let mut e = editor(1);
        e.zoom[1] = 100.;
        rectangle(&mut e, 0.0625, -0.0625, 1., 1.);
        e.panel_action(A::Polygon, &textures()).unwrap();
        hover(&mut e, [0.0925, 2.1, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [0.0625, 2., 0.],
        );
        assert_eq!(e.model.inference.as_ref().unwrap().guides.len(), 1);
        assert_eq!(e.model.inference.as_ref().unwrap().guides[0].axis, 0);
        snapshot(&mut e, "axis-alignment");
        let before = e.doc.clone();
        e.modifiers(false, true);
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [0., 2., 0.],
        );
        assert!(e.model.inference.as_ref().unwrap().guides.is_empty());
        e.modifiers(false, false);
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [0.0625, 2., 0.],
        );
        hover(&mut e, [0.1425, 2.1, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [0.25, 2., 0.],
        );
        assert!(e.model.inference.as_ref().unwrap().guides.is_empty());
        assert_eq!(e.doc, before);
        assert!(e.undo.is_empty());
        // Independent horizontal and vertical references can create an intersection.
        let plane = e.model.plane.clone().unwrap();
        e.model.profiles = vec![
            sketch(
                &plane,
                &[[0.0625, -2., 0.], [-0.9375, -2., 0.], [-0.9375, -3., 0.]],
            ),
            sketch(
                &plane,
                &[[-2., 0.1875, 0.], [-3., 0.1875, 0.], [-3., -0.8125, 0.]],
            ),
        ];
        hover(&mut e, [0.09, 0.21, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [0.0625, 0.1875, 0.],
        );
        assert_eq!(e.model.inference.as_ref().unwrap().guides.len(), 2);
    }
    #[test]
    fn mesh_vertices_split_edge_midpoints_and_only_coplanar_geometry_are_references() {
        let mut e = editor(1);
        e.zoom[1] = 100.;
        e.center = [1., 1., 0.];
        e.snap = 0.5;
        e.doc.insert(
            Brush::cuboid(0, [0.; 3], [2., 2., 1.], "m")
                .splice_edge([0.5, 0., 0.])
                .unwrap(),
        );
        e.doc
            .insert(Brush::cuboid(0, [4., 0., 0.25], [5., 1., 1.25], "m"));
        let plane = e.model.plane.clone().unwrap();
        let refs = e.mesh_draw_references(&plane);
        assert!(
            refs.iter()
                .any(|r| same(r.point, [0.5, 0., 0.]) && r.kind == ReferenceKind::Corner)
        );
        assert!(
            refs.iter()
                .any(|r| same(r.point, [0.25, 0., 0.]) && r.kind == ReferenceKind::Midpoint)
        );
        assert!(
            refs.iter()
                .any(|r| same(r.point, [1.25, 0., 0.]) && r.kind == ReferenceKind::Midpoint)
        );
        assert!(
            !refs
                .iter()
                .any(|r| same(r.point, [1., 0., 0.]) && r.kind == ReferenceKind::Midpoint)
        );
        assert!(!refs.iter().any(|r| r.point[0] >= 4.));
        e.panel_action(A::Polygon, &textures()).unwrap();
        hover(&mut e, [1.25, 0., 0.], (2, 1));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.25, 0., 0.],
        );
        let marker = e.model.inference.as_ref().unwrap().marker.unwrap();
        assert_eq!(marker.0.kind, ReferenceKind::Midpoint);
        assert!(marker.1);
        snapshot(&mut e, "mesh-midpoint");
        click(&mut e, [1.25, 0., 0.]);
        near(e.model.sketch.as_ref().unwrap().points[0], [1.25, 0., 0.]);
        // The same midpoint can provide an alignment guide far along its axis.
        hover(&mut e, [1.28, 2.5, 0.], (0, 0));
        let guide = e
            .model
            .inference
            .as_ref()
            .unwrap()
            .guides
            .iter()
            .find(|g| g.axis == 0)
            .unwrap();
        assert_eq!(guide.source.kind, ReferenceKind::Midpoint);
        near(guide.source.point, [1.25, 0., 0.]);
    }
    #[test]
    fn off_lattice_midpoints_are_marked_without_forcing_architecture_and_props_can_snap_exactly() {
        let mut e = editor(1);
        e.zoom[1] = 100.;
        let plane = e.model.plane.clone().unwrap();
        e.model.profiles = vec![sketch(
            &plane,
            &[[0., 0., 0.], [0.0625, 0., 0.], [0., 0.0625, 0.]],
        )];
        e.panel_action(A::Polygon, &textures()).unwrap();
        hover(&mut e, [0.03125, 0., 0.], (0, 0));
        let marker = e.model.inference.as_ref().unwrap().marker.unwrap();
        assert_eq!(marker.0.kind, ReferenceKind::Midpoint);
        assert!(!marker.1);
        assert!(!same(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [0.03125, 0., 0.]
        ));
        e.model.prop = true;
        e.model_pointer();
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [0.03125, 0., 0.],
        );
        assert!(e.model.inference.as_ref().unwrap().marker.unwrap().1);
    }
    #[test]
    fn alignment_uses_rotated_plane_axes_and_screen_radius_in_perspective() {
        let mut e = editor(1);
        e.zoom[1] = 100.;
        e.model.prop = true;
        let mut plane = Workplane::world(2, 0.);
        plane.u = unit([1., 1., 0.]);
        plane.v = cross(plane.n, plane.u);
        e.model.plane = Some(plane.clone());
        e.model.profiles = vec![sketch(
            &plane,
            &[
                plane.point(0.3, 0.),
                plane.point(1.3, 0.),
                plane.point(1.3, 1.),
                plane.point(0.3, 1.),
            ],
        )];
        e.panel_action(A::Polygon, &textures()).unwrap();
        hover(&mut e, plane.point(0.32, 2.), (0, 0));
        let snapped = e.model.sketch.as_ref().unwrap().hover.unwrap();
        assert!((plane.local(snapped)[0] - 0.3).abs() < 1e-9);
        assert!(on_plane(&plane, snapped));
        let mut e = editor(3);
        rectangle(&mut e, 0.0625, -0.0625, 1., 1.);
        let plane = e.model.plane.clone().unwrap();
        e.panel_action(A::Polygon, &textures()).unwrap();
        hover(&mut e, plane.point(0.0625, 2.), (2, 0));
        let snapped = e.model.sketch.as_ref().unwrap().hover.unwrap();
        assert!((plane.local(snapped)[0] - 0.0625).abs() < 1e-9);
        assert!(!e.model.inference.as_ref().unwrap().guides.is_empty());
    }
}
