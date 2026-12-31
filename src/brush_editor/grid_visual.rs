//! Display-only grid extents and feathering; snapping stays on the authoring grid.
use super::*;
use workplane::Workplane;

#[derive(Clone)]
pub(super) struct GridPatch {
    pub plane: Workplane,
    pub lines: Vec<(V, V)>,
    pub step: f64,
    edges: Vec<([f64; 2], [f64; 2])>,
    fade: f64,
    margin: f64,
    glow: bool,
}
impl GridPatch {
    fn new(
        plane: &Workplane,
        grid: &Grid,
        regions: Vec<Vec<V>>,
        edges: Vec<(V, V)>,
        mut step: f64,
        fade: f64,
        margin: f64,
    ) -> Self {
        let (axis, a, b) = plane.grid_axes();
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in regions.iter().flatten() {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]).max(-LIMIT * 4.);
                hi[i] = hi[i].max(p[i]).min(LIMIT * 4.);
            }
        }
        for i in 0..3 {
            let border = margin * (plane.u[i].abs() + plane.v[i].abs());
            lo[i] -= border;
            hi[i] += border;
        }
        // Coarsen display lines only, in whole power-of-two multiples of the active step.
        while ((hi[a] - lo[a]).max(hi[b] - lo[b])) / step > 256. {
            step *= 2.;
        }
        let mut lines = vec![];
        for (fixed, varying) in [(a, b), (b, a)] {
            let first = ((lo[fixed] - grid.origin[fixed]) / step).floor() as i64;
            let last = ((hi[fixed] - grid.origin[fixed]) / step).ceil() as i64;
            for i in first..=last {
                let mut start = plane.origin;
                let mut end = plane.origin;
                start[fixed] = grid.origin[fixed] + i as f64 * step;
                end[fixed] = start[fixed];
                start[varying] = grid.origin[varying]
                    + ((lo[varying] - grid.origin[varying]) / step).floor() * step;
                end[varying] = grid.origin[varying]
                    + ((hi[varying] - grid.origin[varying]) / step).ceil() * step;
                lines.push((
                    plane.solve_grid_point(start, axis),
                    plane.solve_grid_point(end, axis),
                ));
            }
        }
        Self {
            plane: plane.clone(),
            glow: false,
            lines,
            step,
            fade: fade.max(1e-7),
            margin,
            edges: edges
                .into_iter()
                .map(|(a, b)| (plane.local(a), plane.local(b)))
                .collect(),
        }
    }
    fn rectangle(
        plane: &Workplane,
        grid: &Grid,
        lo: [f64; 2],
        hi: [f64; 2],
        step: f64,
        fade: f64,
    ) -> Self {
        let p = vec![
            plane.point(lo[0], lo[1]),
            plane.point(hi[0], lo[1]),
            plane.point(hi[0], hi[1]),
            plane.point(lo[0], hi[1]),
        ];
        let edges = (0..4).map(|i| (p[i], p[(i + 1) % 4])).collect();
        Self::new(plane, grid, vec![p], edges, step, fade, 0.)
    }
    pub fn guide(&self, axis: usize, coordinate: f64) -> Self {
        let mut patch = self.clone();
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for (a, b) in &self.lines {
            for p in [a, b] {
                let local = self.plane.local(*p);
                lo = lo.min(local[1 - axis]);
                hi = hi.max(local[1 - axis]);
            }
        }
        patch.lines.clear();
        patch.glow = true;
        if lo.is_finite() && hi.is_finite() {
            let mut a = [coordinate; 2];
            let mut b = a;
            a[1 - axis] = lo;
            b[1 - axis] = hi;
            patch
                .lines
                .push((self.plane.point(a[0], a[1]), self.plane.point(b[0], b[1])));
        }
        patch
    }
    pub fn opacity(&self, p: [f64; 2]) -> f64 {
        // Ray parity over the union boundary includes islands and excludes holes,
        // without revisiting every source polygon for every rendered pixel.
        let mut inside = false;
        for (a, b) in &self.edges {
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                inside = !inside;
            }
        }
        if !inside && self.margin == 0. {
            return 0.;
        }
        let distance = self
            .edges
            .iter()
            .map(|(a, b)| {
                let d = [b[0] - a[0], b[1] - a[1]];
                let v = [p[0] - a[0], p[1] - a[1]];
                let t = ((v[0] * d[0] + v[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-20))
                    .clamp(0., 1.);
                ((v[0] - t * d[0]).powi(2) + (v[1] - t * d[1]).powi(2)).sqrt()
            })
            .fold(f64::INFINITY, f64::min);
        let signed = if inside { distance } else { -distance };
        smooth((signed + self.margin) / (self.fade + self.margin))
    }
}
fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl BrushEditor {
    pub(super) fn grid_patch(
        &self,
        plane: &Workplane,
        focus: V,
        step: f64,
        count: i32,
    ) -> GridPatch {
        // World-plane defaults and their minimum drawing footprints are twice as wide.
        let count = if plane.regions.is_empty() {
            count * 2
        } else {
            count
        };
        let mut points: Vec<V> = self
            .model
            .profiles
            .iter()
            .enumerate()
            .filter(|(i, _)| self.model.sketch.is_none() || self.model.profile_index != Some(*i))
            .flat_map(|(_, s)| s.points.iter().copied())
            .collect();
        if let Some(s) = &self.model.sketch {
            points.extend(s.points.iter().copied());
            if (!s.closed || self.model.draw_mode)
                && (!points.is_empty() || plane.regions.is_empty())
            {
                if let Some(hover) = s.hover {
                    points.push(hover);
                    if s.kind == modeling::SketchKind::Rectangle && !s.points.is_empty() {
                        let a = plane.local(s.points[0]);
                        let b = plane.local(hover);
                        points.push(plane.point(a[0], b[1]));
                        points.push(plane.point(b[0], a[1]));
                    }
                }
            }
        }
        if !points.is_empty() {
            let mut lo = [f64::INFINITY; 2];
            let mut hi = [f64::NEG_INFINITY; 2];
            for p in points {
                let p = plane.local(p);
                for i in 0..2 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            let span = (hi[0] - lo[0]).max(hi[1] - lo[1]);
            let padding = (step * 2.).max(span * 0.1);
            for i in 0..2 {
                let center = (lo[i] + hi[i]) * 0.5;
                let radius = ((hi[i] - lo[i]) * 0.5 + padding).max(step * count as f64);
                lo[i] = center - radius;
                hi[i] = center + radius;
            }
            return GridPatch::rectangle(plane, &self.doc.grid, lo, hi, step, padding);
        }
        if !plane.regions.is_empty() {
            let points: Vec<_> = plane
                .regions
                .iter()
                .flatten()
                .map(|p| plane.local(*p))
                .collect();
            let mut lo = [f64::INFINITY; 2];
            let mut hi = [f64::NEG_INFINITY; 2];
            for p in points {
                for i in 0..2 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
            let fade = ((hi[0] - lo[0]).min(hi[1] - lo[1]) * 0.2)
                .min(step * 2.)
                .max(1e-6);
            return GridPatch::new(
                plane,
                &self.doc.grid,
                plane.regions.clone(),
                plane.region_edges.clone(),
                step,
                fade,
                (step * 8.).max((hi[0] - lo[0]).min(hi[1] - lo[1]) * 0.4),
            );
        }
        // Enlarge the default footprint while keeping spacing, phase and edge feathering.
        let (axis, a, b) = plane.grid_axes();
        let mut center = focus;
        for i in [a, b] {
            center[i] = self.doc.grid.snap_coordinate(focus[i], i, step);
        }
        let mut regions = vec![];
        let radius = step * count as f64;
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let mut p = center;
            p[a] += x * radius;
            p[b] += y * radius;
            regions.push(plane.solve_grid_point(p, axis));
        }
        let edges = (0..4).map(|i| (regions[i], regions[(i + 1) % 4])).collect();
        let mut patch = GridPatch::new(
            plane,
            &self.doc.grid,
            vec![regions],
            edges,
            step,
            radius * 0.25,
            0.,
        );
        patch.lines = plane.grid_lines(&self.doc.grid, focus, step, count);
        patch
    }
    pub(super) fn draw_grid_patch(
        &self,
        c: &mut Canvas<'_>,
        v: usize,
        r: Rect,
        patch: &GridPatch,
        color: [u8; 4],
        depth: Option<&[f32]>,
    ) {
        debug_assert!(patch.step.is_finite() && patch.step > 0.);
        let pos = self.camera.position;
        let origin = [pos.x as f64, pos.y as f64, pos.z as f64];
        let look = self.camera.look_direction();
        let forward = [look.x as f64, look.y as f64, look.z as f64];
        let projection = Projection::new(90., r.3 as f32 / r.2 as f32, 0.1, 20000.).unwrap();
        let scale = projection.matrix().get(2, 2) as f64;
        let offset = projection.matrix().get(3, 2) as f64;
        for &(mut a, mut b) in &patch.lines {
            let mut za = dot(sub(a, origin), forward);
            let mut zb = dot(sub(b, origin), forward);
            if v == 3 {
                if za < 0.101 && zb < 0.101 {
                    continue;
                }
                if za < 0.101 {
                    a = add(a, mul(sub(b, a), (0.101 - za) / (zb - za)));
                    za = 0.101;
                }
                if zb < 0.101 {
                    b = add(b, mul(sub(a, b), (0.101 - zb) / (za - zb)));
                    zb = 0.101;
                }
            }
            let project = |p| {
                if v == 3 {
                    self.project(p, r)
                } else {
                    Some(self.screen(p, v, r))
                }
            };
            let Some((ap, bp)) = project(a).zip(project(b)) else {
                continue;
            };
            let ua = patch.plane.local(a);
            let ub = patch.plane.local(b);
            raster_line(c, ap, bp, r, color, patch.glow, |t, x, y| {
                let world_t = if v == 3 {
                    (t / zb) / ((1. - t) / za + t / zb)
                } else {
                    t
                };
                if let Some(depth) = depth {
                    let z = 1. / ((1. - t) / za + t / zb);
                    let index = ((y - r.1) * r.2 + x - r.0) as usize;
                    if !depth
                        .get(index)
                        .is_some_and(|&scene| scale + offset / z <= scene as f64 + 1e-5)
                    {
                        return 0.;
                    }
                }
                patch.opacity([
                    ua[0] + (ub[0] - ua[0]) * world_t,
                    ua[1] + (ub[1] - ua[1]) * world_t,
                ])
            });
        }
    }
}

pub(super) fn viewport_grid_line(
    c: &mut Canvas<'_>,
    a: (i32, i32),
    b: (i32, i32),
    r: Rect,
    color: [u8; 4],
) {
    raster_line(c, a, b, r, color, false, |_, x, y| {
        let distance = (x - r.0)
            .min(r.0 + r.2 - 1 - x)
            .min(y - r.1)
            .min(r.1 + r.3 - 1 - y);
        smooth(distance as f64 / 28.)
    });
}
fn raster_line(
    c: &mut Canvas<'_>,
    a: (i32, i32),
    b: (i32, i32),
    r: Rect,
    color: [u8; 4],
    glow: bool,
    mut opacity: impl FnMut(f64, i32, i32) -> f64,
) {
    let (x, y) = (a.0 as f64, a.1 as f64);
    let (dx, dy) = (b.0 as f64 - x, b.1 as f64 - y);
    let (mut lo, mut hi) = (0f64, 1f64);
    for (p, q) in [
        (-dx, x - r.0 as f64),
        (dx, (r.0 + r.2 - 1) as f64 - x),
        (-dy, y - r.1 as f64),
        (dy, (r.1 + r.3 - 1) as f64 - y),
    ] {
        if p == 0. {
            if q < 0. {
                return;
            }
        } else {
            let t = q / p;
            if p < 0. {
                lo = lo.max(t);
            } else {
                hi = hi.min(t);
            }
            if lo > hi {
                return;
            }
        }
    }
    let steps = ((hi - lo) * dx.abs().max(dy.abs())).ceil().max(1.) as usize;
    let mut previous = None;
    for i in 0..=steps {
        let t = lo + (hi - lo) * i as f64 / steps as f64;
        let pixel = ((x + dx * t).round() as i32, (y + dy * t).round() as i32);
        if previous == Some(pixel) || !r.contains(pixel.0, pixel.1) {
            continue;
        }
        previous = Some(pixel);
        let alpha = opacity(t, pixel.0, pixel.1).clamp(0., 1.);
        if alpha <= 0. {
            continue;
        }
        let radius = if glow { 1i32 } else { 0 };
        for dx in -radius..=radius {
            for dy in -radius..=radius {
                let (x, y) = (pixel.0 + dx, pixel.1 + dy);
                if !r.contains(x, y) {
                    continue;
                }
                let alpha = if dx == 0 && dy == 0 {
                    alpha
                } else {
                    alpha * 0.14
                };
                let index = (y as usize * c.width as usize + x as usize) * 4;
                for (i, channel) in color.iter().enumerate().take(3) {
                    c.frame[index + i] = (c.frame[index + i] as f64 * (1. - alpha)
                        + *channel as f64 * alpha)
                        .round() as u8;
                }
                c.frame[index + 3] = 255;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modeling::{PanelAction as A, Sketch, SketchKind};
    fn editor() -> BrushEditor {
        BrushEditor::new(
            Document::empty(),
            "/tmp/bella-grid-visual-unused.bbrush".into(),
            true,
        )
    }
    fn polygon(plane: &Workplane, points: &[V], closed: bool) -> Sketch {
        Sketch {
            plane: plane.clone(),
            points: points.to_vec(),
            closed,
            kind: SketchKind::Polygon,
            hover: None,
            selected: None,
        }
    }
    fn opacity(patch: &GridPatch, p: V) -> f64 {
        patch.opacity(patch.plane.local(p))
    }
    #[test]
    fn larger_default_grid_keeps_spacing_phase_and_has_a_smooth_edge_fade() {
        let mut e = editor();
        e.doc.grid.origin = [0.03125, -0.015625, 0.046875];
        let mut plane = Workplane::world(1, e.doc.grid.origin[1]);
        plane.origin = e.doc.grid.origin;
        let patch = e.grid_patch(&plane, plane.origin, 0.25, 10);
        assert_eq!(
            patch.lines,
            plane.grid_lines(&e.doc.grid, plane.origin, 0.25, 20)
        );
        assert_eq!(opacity(&patch, plane.origin), 1.);
        assert_eq!(opacity(&patch, plane.point(5., 0.)), 0.);
        let edge = opacity(&patch, plane.point(4.8, 0.));
        let middle = opacity(&patch, plane.point(4.4, 0.));
        assert!(edge > 0. && edge < middle && middle < 1.);
        for (a, b) in patch.lines {
            assert!(e.doc.grid.contains(a) && e.doc.grid.contains(b));
        }
    }
    #[test]
    fn face_grid_has_a_visible_external_fade_border_without_internal_group_seams() {
        let mut e = editor();
        e.doc
            .insert(Brush::cuboid(0, [-4., 0., -1.], [4., 1., 1.], "grid"));
        e.face = Some((1, 4));
        e.panel_action(A::FacePlane, &[]).unwrap();
        let plane = e.model.plane.as_ref().unwrap();
        let patch = e.grid_patch(plane, [100.; 3], 0.25, 10);
        assert_eq!(opacity(&patch, [0., 1., 0.]), 1.);
        let inside = opacity(&patch, [3.9, 1., 0.]);
        let outside = opacity(&patch, [4.1, 1., 0.]);
        assert!(outside > 0. && outside < inside);
        assert!(opacity(&patch, [4.6, 1., 0.]) > 0.);
        assert!(opacity(&patch, [5.1, 1., 0.]) > 0.);
        assert_eq!(opacity(&patch, [6.1, 1., 0.]), 0.);
        let lo = patch
            .lines
            .iter()
            .flat_map(|(a, b)| [a[0], b[0]])
            .fold(f64::INFINITY, f64::min);
        let hi = patch
            .lines
            .iter()
            .flat_map(|(a, b)| [a[0], b[0]])
            .fold(f64::NEG_INFINITY, f64::max);
        assert_eq!((lo, hi), (-6., 6.));
        let mut empty = polygon(plane, &[], false);
        empty.hover = Some([100., 1., 100.]);
        let plane = plane.clone();
        e.model.sketch = Some(empty);
        assert_eq!(e.grid_patch(&plane, [100.; 3], 0.25, 10).lines, patch.lines);
        let mut e = editor();
        e.doc.insert(Brush::cuboid(0, [0.; 3], [1.; 3], "grid"));
        e.doc
            .insert(Brush::cuboid(0, [1., 0., 0.], [2., 1., 1.], "grid"));
        e.doc.group("Grid", vec![1, 2]).unwrap();
        e.face = Some((1, 4));
        e.panel_action(A::FacePlane, &[]).unwrap();
        let plane = e.model.plane.as_ref().unwrap();
        let patch = e.grid_patch(plane, plane.origin, 0.25, 10);
        assert_eq!(opacity(&patch, [1., 1., 0.5]), 1.);
        assert!(opacity(&patch, [2.1, 1., 0.5]) > 0.);
        assert!(opacity(&patch, [2.6, 1., 0.5]) > 0.);
        assert!(opacity(&patch, [3.1, 1., 0.5]) > 0.);
        assert_eq!(opacity(&patch, [4.1, 1., 0.5]), 0.);
        let rect = |x, y, w, h| {
            vec![
                plane.point(x, y),
                plane.point(x + w, y),
                plane.point(x + w, y + h),
                plane.point(x, y + h),
            ]
        };
        let regions = vec![
            rect(0., 0., 3., 1.),
            rect(0., 2., 3., 1.),
            rect(0., 1., 1., 1.),
            rect(2., 1., 1., 1.),
        ];
        let edges = face::union_outline(&regions, plane.n);
        let patch = GridPatch::new(plane, &e.doc.grid, regions, edges, 0.25, 0.2, 0.);
        assert_eq!(opacity(&patch, plane.point(1.5, 1.5)), 0.);
        assert_eq!(opacity(&patch, plane.point(0.5, 1.5)), 1.);
        assert!(opacity(&patch, plane.point(0.99, 1.5)) < 0.1);
    }
    #[test]
    fn drawing_grid_contains_all_profiles_hover_and_rectangle_preview_corners() {
        let mut e = editor();
        let plane = Workplane::world(1, 0.);
        e.model.draw_mode = true;
        e.model.profiles.push(polygon(
            &plane,
            &[[-20., 0., -2.], [-10., 0., -2.], [-10., 0., 2.]],
            true,
        ));
        let mut active = polygon(&plane, &[[30., 0., 6.]], false);
        active.kind = SketchKind::Rectangle;
        active.hover = Some([32., 0., 10.]);
        e.model.sketch = Some(active);
        let patch = e.grid_patch(&plane, [100.; 3], 0.25, 10);
        for p in [
            [-20., 0., -2.],
            [-10., 0., -2.],
            [-10., 0., 2.],
            [30., 0., 6.],
            [32., 0., 10.],
            [30., 0., 10.],
            [32., 0., 6.],
        ] {
            assert_eq!(
                opacity(&patch, p),
                1.,
                "outline or preview outside solid grid interior: {p:?}"
            );
        }
        // Panning/recentering focus cannot drop the first outline from the patch.
        let moved = e.grid_patch(&plane, [-100.; 3], 0.25, 10);
        assert_eq!(patch.lines, moved.lines);
        // Editing a retained outline uses the current positions, not its hidden old copy.
        e.model.profiles = vec![polygon(
            &plane,
            &[[1000., 0., 0.], [1001., 0., 0.], [1001., 0., 1.]],
            true,
        )];
        e.model.profile_index = Some(0);
        e.model.sketch = Some(polygon(
            &plane,
            &[[0., 0., 0.], [1., 0., 0.], [1., 0., 1.]],
            true,
        ));
        let edited = e.grid_patch(&plane, plane.origin, 0.25, 10);
        assert!(edited.lines.len() < 100);
        assert_eq!(opacity(&edited, [1000., 0., 0.]), 0.);
    }
    #[test]
    fn large_drawing_grids_bound_display_work_without_changing_authoring_snap() {
        let mut e = editor();
        e.snap = 0.1875;
        e.doc.grid.origin = [0.03125, 0., 0.046875];
        let mut plane = Workplane::world(1, 0.);
        plane.origin = e.doc.grid.origin;
        e.model.profiles.push(polygon(
            &plane,
            &[
                [-4096., 0., -4096.],
                [4096., 0., 4096.],
                [4096., 0., -4096.],
            ],
            true,
        ));
        let patch = e.grid_patch(&plane, plane.origin, e.snap, 10);
        assert!(patch.lines.len() <= 520);
        assert_eq!(e.snap, 0.1875);
        let factor = patch.step / e.snap;
        assert!((factor.log2() - factor.log2().round()).abs() < 1e-9);
        for (a, b) in &patch.lines {
            for p in [a, b] {
                for axis in [0, 2] {
                    let q = (p[axis] - e.doc.grid.origin[axis]) / patch.step;
                    assert!((q - q.round()).abs() < 1e-8);
                }
            }
        }
    }
    #[test]
    fn faded_grid_blends_into_the_existing_frame_and_renders_face_and_drawing_previews() {
        let mut frame = vec![0; 101 * 101 * 4];
        let mut c = Canvas {
            frame: &mut frame,
            width: 101,
            height: 101,
        };
        c.rect(0, 0, 101, 101, [10, 20, 30, 255]);
        viewport_grid_line(
            &mut c,
            (0, 50),
            (100, 50),
            Rect(0, 0, 101, 101),
            [100, 120, 140, 255],
        );
        let pixel = |x: usize| &frame[(50 * 101 + x) * 4..(50 * 101 + x) * 4 + 4];
        assert_eq!(pixel(0), [10, 20, 30, 255]);
        assert_eq!(pixel(50), [100, 120, 140, 255]);
        assert!(pixel(10)[0] > 10 && pixel(10)[0] < 100);
        let mut e = editor();
        e.doc
            .insert(Brush::cuboid(0, [-4., 0., -1.], [4., 1., 1.], "grid"));
        e.selected.insert(1);
        e.face = Some((1, 4));
        e.panel_action(A::FacePlane, &[]).unwrap();
        e.maximized = Some(0);
        e.center = [0., 1., 0.];
        e.zoom[0] = 40.;
        let textures = vec![Texture {
            name: "grid".into(),
            image: crate::loader::texture::Texture::from_rgba8(
                "grid",
                1,
                1,
                vec![150, 150, 160, 255],
            )
            .unwrap(),
        }];
        let mut frame = vec![0; 800 * 600 * 4];
        e.render(&mut frame, (800, 600), &textures);
        if let Ok(dir) = std::env::var("BELLA_GRID_FRAMES") {
            image::save_buffer(
                format!("{dir}/face-grid.png"),
                &frame,
                800,
                600,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
        e.panel_action(A::XZ, &textures).unwrap();
        let plane = e.model.plane.clone().unwrap();
        e.selected.clear();
        e.face = None;
        e.center = [0.; 3];
        e.zoom[0] = 24.;
        e.model.draw_mode = true;
        e.model.profiles.push(polygon(
            &plane,
            &[[-6., 0., -2.], [-3., 0., -2.], [-3., 0., 1.], [-6., 0., 1.]],
            true,
        ));
        e.model.profiles.push(polygon(
            &plane,
            &[[2., 0., -1.], [5., 0., -1.], [5., 0., 3.]],
            true,
        ));
        let mut draft = polygon(&plane, &[[-1., 0., 4.], [0., 0., 2.]], false);
        draft.hover = Some([6., 0., -3.]);
        e.model.sketch = Some(draft);
        e.render(&mut frame, (800, 600), &textures);
        if let Ok(dir) = std::env::var("BELLA_GRID_FRAMES") {
            image::save_buffer(
                format!("{dir}/drawing-grid.png"),
                &frame,
                800,
                600,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
}
