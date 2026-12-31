//! Transient Perspective editing. All previews derive from the owning Gesture's snapshot.
use super::*;
#[derive(Default)]
pub(super) struct VertexState {
    pub mode: bool,
    pub splice: bool,
    pub shift: bool,
    pub brush: Option<u64>,
    pub points: Vec<V>,
    pub selected: BTreeSet<usize>,
}
#[derive(Clone)]
pub(super) struct VertexDrag {
    brush: u64,
    selected: Vec<usize>,
    anchor: V,
    normal: V,
    initial: V,
    axis: Option<usize>,
    snap: f64,
    valid: bool,
    delta: V,
    rect: Rect,
}
impl BrushEditor {
    pub fn vertex_modifiers(&mut self, shift: bool) {
        self.vertex.shift = shift;
    }
    pub(super) fn clear_vertices(&mut self) {
        self.vertex.brush = None;
        self.vertex.points.clear();
        self.vertex.selected.clear();
    }
    pub(super) fn toggle_vertices(&mut self) {
        self.cancel();
        self.vertex.mode = !self.vertex.mode;
        self.vertex.splice = false;
        self.clear_vertices();
        self.status = if self.vertex.mode {
            "VERTEX: click a brush, click/Shift-click corners; drag corner or X/Y/Z gizmo; Alt+S splice. V exits."
        } else {
            "Vertex mode off; brush/face controls restored"
        }
        .into();
    }
    pub(super) fn toggle_splice(&mut self) {
        self.cancel();
        self.vertex.splice = !self.vertex.splice;
        self.status = if self.vertex.splice {
            "SPLICE: select a brush, click a highlighted edge to add a vertex; drag vertices to shape. Alt+S returns, V exits."
        } else {
            "VERTEX: drag corners or X/Y/Z gizmos; Alt+S splice, V exits."
        }.into();
    }
    fn splice_hit(&self, r: Rect) -> Option<V> {
        let brush = self
            .doc
            .brushes
            .iter()
            .find(|b| Some(b.id) == self.vertex.brush)?;
        let polygons = brush.polygons().ok()?;
        let camera = self.camera.position;
        let origin = [camera.x as f64, camera.y as f64, camera.z as f64];
        let look = self.camera.look_direction();
        let forward = [look.x as f64, look.y as f64, look.z as f64];
        let mut best: Option<(f64, V)> = None;
        for poly in polygons {
            for i in 0..poly.points.len() {
                let a = poly.points[i];
                let b = poly.points[(i + 1) % poly.points.len()];
                let Some((pa, pb)) = self.project(a, r).zip(self.project(b, r)) else {
                    continue;
                };
                let dx = (pb.0 - pa.0) as f64;
                let dy = (pb.1 - pa.1) as f64;
                let len = dx * dx + dy * dy;
                if len < 1. {
                    continue;
                }
                let x = (self.pointer.0 - pa.0) as f64;
                let y = (self.pointer.1 - pa.1) as f64;
                let t = ((x * dx + y * dy) / len).clamp(0., 1.);
                let distance = (x - t * dx).powi(2) + (y - t * dy).powi(2);
                if distance > 49. {
                    continue;
                }
                // Convert screen interpolation to world interpolation before snapping.
                let za = dot(sub(a, origin), forward);
                let zb = dot(sub(b, origin), forward);
                let t = t * za / ((1. - t) * zb + t * za);
                let delta = sub(b, a);
                let axis = (0..3)
                    .max_by(|i, j| delta[*i].abs().total_cmp(&delta[*j].abs()))
                    .unwrap();
                let coordinate = a[axis] + t * delta[axis];
                let snapped = self.doc.grid.snap_coordinate(coordinate, axis, self.snap);
                let t = (snapped - a[axis]) / delta[axis];
                if t <= EPS || t >= 1. - EPS {
                    continue;
                }
                let point = add(a, mul(delta, t));
                if !self.vertex_visible(point, r, false)
                    || self
                        .vertex
                        .points
                        .iter()
                        .any(|p| dot(sub(*p, point), sub(*p, point)) < EPS * EPS * 16.)
                {
                    continue;
                }
                if best.as_ref().is_none_or(|(d, _)| distance < *d) {
                    best = Some((distance, point));
                }
            }
        }
        best.map(|(_, p)| p)
    }
    fn insert_splice(&mut self, point: V) {
        let Some(id) = self.vertex.brush else {
            return;
        };
        let before = self.doc.clone();
        let result = (|| {
            let brush = self
                .doc
                .brushes
                .iter_mut()
                .find(|b| b.id == id)
                .ok_or("Source brush missing")?;
            *brush = brush.splice_edge(point)?;
            self.doc.accept_from(&before)
        })();
        if let Err(error) = result {
            self.doc = before;
            self.status = format!("Cannot splice: {error}");
            return;
        }
        self.commit(before);
        self.vertex.brush = Some(id);
        self.vertex.points = self
            .doc
            .brushes
            .iter()
            .find(|b| b.id == id)
            .unwrap()
            .corners()
            .unwrap()
            .into_iter()
            .map(|c| c.point)
            .collect();
        self.vertex.selected = self
            .vertex
            .points
            .iter()
            .enumerate()
            .filter(|(_, p)| dot(sub(**p, point), sub(**p, point)) < EPS * EPS * 16.)
            .map(|(i, _)| i)
            .collect();
        self.status = "Vertex spliced | drag the new handle or X/Y/Z gizmo; Alt+S returns to vertices; Ctrl+Z undo".into();
    }
    fn vertex_anchor(&self) -> Option<V> {
        if self.vertex.selected.is_empty() {
            return None;
        }
        Some(mul(
            self.vertex
                .selected
                .iter()
                .fold([0.; 3], |p, i| add(p, self.vertex.points[*i])),
            1. / self.vertex.selected.len() as f64,
        ))
    }
    /// Exact world-point ray avoids rounded-pixel silhouette misses. Same half spaces
    /// and positive camera distance as scene picking; tolerance only offsets the surface.
    fn vertex_visible(&self, p: V, r: Rect, ignore_active: bool) -> bool {
        let Some(pixel) = self.project(p, r) else {
            return false;
        };
        if !r.contains(pixel.0, pixel.1) {
            return false;
        }
        let c = self.camera.position;
        let o = [c.x as f64, c.y as f64, c.z as f64];
        let delta = sub(p, o);
        let distance = dot(delta, delta).sqrt();
        if distance < EPS {
            return false;
        }
        let ray = mul(delta, 1. / distance);
        self.doc
            .brushes
            .iter()
            .filter(|b| !ignore_active || Some(b.id) != self.vertex.brush)
            .all(|b| b.ray(o, ray).is_none_or(|(t, _)| t >= distance - EPS * 8.))
    }
    fn vertex_hit(&self, r: Rect) -> Option<usize> {
        let c = self.camera.position;
        let look = self.camera.look_direction();
        let o = [c.x as f64, c.y as f64, c.z as f64];
        let f = [look.x as f64, look.y as f64, look.z as f64];
        self.vertex
            .points
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                if !self.vertex_visible(*p, r, false) {
                    return None;
                }
                let s = self.project(*p, r)?;
                let distance = ((s.0 - self.pointer.0) as f64).powi(2)
                    + ((s.1 - self.pointer.1) as f64).powi(2);
                (distance <= 49.).then_some((i, distance, dot(sub(*p, o), f)))
            })
            .min_by(|a, b| {
                a.1.total_cmp(&b.1)
                    .then(a.2.total_cmp(&b.2))
                    .then(a.0.cmp(&b.0))
            })
            .map(|h| h.0)
    }
    fn vertex_axes(&self, r: Rect) -> Vec<(usize, V, V, bool)> {
        let Some(anchor) = self.vertex_anchor() else {
            return vec![];
        };
        if !self.vertex_visible(anchor, r, true) {
            return vec![];
        }
        let c = self.camera.position;
        let look = self.camera.look_direction();
        let f = [look.x as f64, look.y as f64, look.z as f64];
        let depth = dot(sub(anchor, [c.x as f64, c.y as f64, c.z as f64]), f);
        (0..3)
            .map(|axis| {
                let mut end = anchor;
                end[axis] += depth * 68. / r.3 as f64;
                (axis, anchor, end, f[axis].abs() < 0.98)
            })
            .collect()
    }
    fn vertex_axis_hit(&self, r: Rect) -> Option<(usize, bool)> {
        self.vertex_axes(r)
            .into_iter()
            .filter_map(|(axis, a, b, available)| {
                let a = self.project(a, r)?;
                let b = self.project(b, r)?;
                let d = [(b.0 - a.0) as f64, (b.1 - a.1) as f64];
                let len = d[0] * d[0] + d[1] * d[1];
                if len < 1. {
                    return None;
                }
                let p = [(self.pointer.0 - a.0) as f64, (self.pointer.1 - a.1) as f64];
                let t = ((p[0] * d[0] + p[1] * d[1]) / len).clamp(0., 1.);
                let distance = (p[0] - t * d[0]).powi(2) + (p[1] - t * d[1]).powi(2);
                (t * len.sqrt() > 9. && distance <= 36.).then_some((axis, available, distance))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))
            .map(|(i, a, _)| (i, a))
    }
    pub(super) fn vertex_mouse(&mut self, r: Rect, textures: &[Texture]) {
        let hit = self.vertex_hit(r);
        if self.vertex.splice && hit.is_none() && self.vertex_axis_hit(r).is_none() {
            if let Some(point) = self.splice_hit(r) {
                self.insert_splice(point);
                return;
            }
        }
        let mut axis = None;
        if let Some(i) = hit {
            if self.vertex.shift {
                if !self.vertex.selected.insert(i) {
                    self.vertex.selected.remove(&i);
                }
                return;
            }
            if !self.vertex.selected.contains(&i) {
                self.vertex.selected.clear();
                self.vertex.selected.insert(i);
            }
        } else if let Some((i, available)) = self.vertex_axis_hit(r) {
            if !available {
                self.status = "Axis unavailable: turn the camera away from this axis".into();
                return;
            }
            axis = Some(i);
        } else {
            let (o, d) = self.ray(self.pointer, 3, r);
            let id = self
                .doc
                .brushes
                .iter()
                .filter_map(|b| b.ray(o, d).map(|(t, _)| (t, b.id)))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
                .map(|(_, id)| id);
            if id != self.vertex.brush {
                self.clear_vertices();
            }
            self.vertex.selected.clear();
            self.vertex.brush = id;
            if let Some(id) = id {
                self.selected.clear();
                self.selected.insert(id);
                self.face = None;
                self.face_selection.clear();
                self.vertex.points = self
                    .doc
                    .brushes
                    .iter()
                    .find(|b| b.id == id)
                    .unwrap()
                    .corners()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|c| c.point)
                    .collect();
            }
            return;
        }
        let Some(anchor) = self.vertex_anchor() else {
            return;
        };
        let (o, ray) = self.ray(self.pointer, 3, r);
        let look = self.camera.look_direction();
        let forward = [look.x as f64, look.y as f64, look.z as f64];
        let normal = if let Some(axis) = axis {
            let mut a = [0.; 3];
            a[axis] = 1.;
            let n = sub(forward, mul(a, dot(a, forward)));
            if dot(n, n) < 0.0396 {
                self.status = "Axis unavailable: nearly view aligned".into();
                return;
            }
            unit(n)
        } else {
            forward
        };
        let Some(initial) = plane_hit(o, ray, anchor, normal) else {
            self.status = "Drag plane is parallel to pointer ray".into();
            return;
        };
        self.gesture = Some(Gesture {
            before: self.doc.clone(),
            start: anchor,
            view: 3,
            start_pixel: self.pointer,
            last: anchor,
            button: MouseButton::Left,
            pan: self.center,
            material: textures[self.current].name.clone(),
            handle: None,
            perspective: None,
            vertex: Some(VertexDrag {
                brush: self.vertex.brush.unwrap(),
                selected: self.vertex.selected.iter().copied().collect(),
                anchor,
                normal,
                initial,
                axis,
                snap: self.snap,
                valid: true,
                delta: [0.; 3],
                rect: r,
            }),
        });
        self.status = "Vertex drag: snap translation | Escape cancels | release commits".into();
    }
    pub(super) fn vertex_pointer(&mut self, g: &Gesture, p: (i32, i32)) {
        let drag = g.vertex.as_ref().unwrap();
        let result: Result<(Document, V), String> = (|| {
            if !self.view_at(p).is_some_and(|(v, r)| {
                v == 3
                    && (r.0, r.1, r.2, r.3) == (drag.rect.0, drag.rect.1, drag.rect.2, drag.rect.3)
            }) {
                return Err("Pointer outside frozen Perspective view".into());
            }
            let (o, d) = self.ray(p, 3, drag.rect);
            let intersection = plane_hit(o, d, drag.anchor, drag.normal)
                .ok_or("Pointer ray parallel to drag plane")?;
            let delta: V = std::array::from_fn(|i| {
                if drag.axis.is_none_or(|a| a == i) {
                    g.before
                        .grid
                        .snap_delta(intersection[i] - drag.initial[i], drag.snap)
                } else {
                    0.
                }
            });
            let before = g
                .before
                .brushes
                .iter()
                .find(|b| b.id == drag.brush)
                .ok_or("Source brush missing")?;
            let replacement = before.move_corners(&drag.selected, delta)?;
            let mut doc = g.before.clone();
            *doc.brushes.iter_mut().find(|b| b.id == drag.brush).unwrap() = replacement;
            doc.accept_from(&g.before)?;
            Ok((doc, delta))
        })();
        match result {
            Ok((doc, delta)) => {
                self.doc = doc;
                let before = g
                    .before
                    .brushes
                    .iter()
                    .find(|b| b.id == drag.brush)
                    .unwrap();
                let source = before.corners().unwrap();
                let selected: Vec<_> = drag
                    .selected
                    .iter()
                    .map(|&i| add(source[i].point, delta))
                    .collect();
                self.vertex.points = self
                    .doc
                    .brushes
                    .iter()
                    .find(|b| b.id == drag.brush)
                    .unwrap()
                    .corners()
                    .unwrap()
                    .into_iter()
                    .map(|c| c.point)
                    .collect();
                self.vertex.selected = self
                    .vertex
                    .points
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        selected
                            .iter()
                            .any(|q| dot(sub(**p, *q), sub(**p, *q)) < EPS * EPS * 16.)
                    })
                    .map(|(i, _)| i)
                    .collect();
                if let Some(active) = self.gesture.as_mut().and_then(|g| g.vertex.as_mut()) {
                    active.valid = true;
                    active.delta = delta;
                }
                self.status = format!(
                    "Vertex delta {:.3?}; release commits, Escape cancels",
                    delta
                );
            }
            Err(e) => {
                if let Some(active) = self.gesture.as_mut().and_then(|g| g.vertex.as_mut()) {
                    active.valid = false;
                }
                self.status = format!("Invalid vertex edit: {e}; release cancels");
            }
        }
    }
    pub(super) fn vertex_finish(&mut self, g: Gesture) {
        let drag = g.vertex.as_ref().unwrap();
        if !drag.valid {
            self.doc = g.before;
            self.clear_vertices();
            self.status = "Invalid final vertex edit cancelled".into();
            return;
        }
        let id = drag.brush;
        let selected: Vec<V> = self
            .vertex
            .selected
            .iter()
            .map(|i| self.vertex.points[*i])
            .collect();
        self.commit(g.before);
        self.vertex.brush = Some(id);
        self.vertex.points = self
            .doc
            .brushes
            .iter()
            .find(|b| b.id == id)
            .unwrap()
            .corners()
            .unwrap()
            .into_iter()
            .map(|c| c.point)
            .collect();
        self.vertex.selected = self
            .vertex
            .points
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                selected
                    .iter()
                    .any(|q| dot(sub(**p, *q), sub(**p, *q)) < EPS * EPS * 16.)
            })
            .map(|(i, _)| i)
            .collect();
        self.status = "Vertex edit finished | drag again, Shift-click adds/removes, V exits".into();
    }
    pub(super) fn draw_vertices(&self, c: &mut Canvas<'_>, r: Rect) {
        if !self.vertex.mode {
            return;
        }
        if self.vertex.splice {
            c.text(
                r.0 + 8,
                r.1 + 8,
                "SPLICE: CLICK EDGE | ALT+S VERTICES",
                1,
                ACCENT,
            );
            if let Some(p) = self.splice_hit(r) {
                if let Some((x, y)) = self.project(p, r) {
                    for d in -6..=6 {
                        if r.contains(x + d, y) {
                            c.rect(x + d, y, 1, 1, [100, 255, 180, 255]);
                        }
                        if r.contains(x, y + d) {
                            c.rect(x, y + d, 1, 1, [100, 255, 180, 255]);
                        }
                    }
                }
            }
        }
        let hovered = self.vertex_hit(r);
        for (axis, a, b, available) in self.vertex_axes(r) {
            if !available {
                c.text(
                    r.0 + 8,
                    r.1 + 24,
                    &format!("{} AXIS UNAVAILABLE: TURN CAMERA", ["X", "Y", "Z"][axis]),
                    1,
                    MUTED,
                );
            }
            if let Some((a, b)) = self.project(a, r).zip(self.project(b, r)) {
                let color = if available {
                    [
                        [255, 100, 100, 255],
                        [100, 255, 140, 255],
                        [110, 170, 255, 255],
                    ][axis]
                } else {
                    MUTED
                };
                super::workspace::line(c, a, b, r, color);
                if r.contains(b.0, b.1) && r.contains(b.0 + 7, b.1 + 8) {
                    c.text(b.0, b.1, ["X", "Y", "Z"][axis], 1, color);
                }
            }
        }
        for (i, p) in self.vertex.points.iter().enumerate() {
            if !self.vertex_visible(*p, r, false) {
                continue;
            }
            if let Some((x, y)) = self.project(*p, r) {
                let color = if Some(i) == hovered {
                    [255, 255, 255, 255]
                } else if self.vertex.selected.contains(&i) {
                    [100, 255, 180, 255]
                } else {
                    ACCENT
                };
                // Explicit clipping makes drawing and the seven-pixel hit radius agree.
                for dx in -4..=4 {
                    for dy in -4..=4 {
                        if r.contains(x + dx, y + dy) {
                            c.rect(x + dx, y + dy, 1, 1, color);
                        }
                    }
                }
            }
        }
    }
}
fn plane_hit(o: V, d: V, p: V, n: V) -> Option<V> {
    let denom = dot(d, n);
    if denom.abs() < 1e-6 {
        return None;
    }
    let t = dot(sub(p, o), n) / denom;
    (t.is_finite() && t > 0.).then(|| add(o, mul(d, t)))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(super) fn textures() -> Vec<Texture> {
        vec![Texture {
            name: "brick.png".into(),
            image: crate::loader::texture::Texture::from_rgba8(
                "brick",
                1,
                1,
                vec![180, 120, 60, 255],
            )
            .unwrap(),
        }]
    }
    pub(super) fn editor() -> BrushEditor {
        let mut d = Document::empty();
        d.insert(Brush::cuboid(0, [-1.; 3], [1.; 3], "brick.png"));
        let mut e = BrushEditor::new(d, "/tmp/vertex-unused.bbrush".into(), true);
        e.set_four_view_layout(true);
        e.set_model_panel(false);
        e.camera.position = vec([-4., 3., -6.]);
        e.camera.yaw = -(4f32 / 6.).atan();
        e.camera.pitch = -(3f32 / 52f32.sqrt()).atan();
        e.snap = 0.5;
        e.key(Key::V, false, &textures());
        e
    }
    pub(super) fn rect(e: &BrushEditor) -> Rect {
        e.views().into_iter().find(|(v, _)| *v == 3).unwrap().1
    }
    pub(super) fn click(e: &mut BrushEditor, p: (i32, i32)) {
        e.pointer(p);
        e.mouse(MouseButton::Left, true, false, &textures());
        e.mouse(MouseButton::Left, false, false, &textures());
    }
    pub(super) fn activate(e: &mut BrushEditor) {
        let p = e.project([0.; 3], rect(e)).unwrap();
        click(e, p);
        assert_eq!(e.vertex.brush, Some(1));
        assert_eq!(e.vertex.points.len(), 8);
    }
    pub(super) fn select(e: &mut BrushEditor, p: V) {
        let i = e.vertex.points.iter().position(|q| *q == p).unwrap();
        let pixel = e.project(p, rect(e)).unwrap();
        click(e, pixel);
        assert!(e.vertex.selected.contains(&i));
    }
    pub(super) fn start_axis(e: &mut BrushEditor, axis: usize) -> (V, V) {
        let r = rect(e);
        let (_, a, b, available) = e
            .vertex_axes(r)
            .into_iter()
            .find(|(i, _, _, _)| *i == axis)
            .unwrap();
        assert!(available);
        for t in [0.6, 0.75, 0.9, 1.] {
            let world = add(a, mul(sub(b, a), t));
            let pixel = e.project(world, r).unwrap();
            e.pointer(pixel);
            if e.vertex_hit(r).is_none() && e.vertex_axis_hit(r) == Some((axis, true)) {
                e.mouse(MouseButton::Left, true, false, &textures());
                assert_eq!(
                    e.gesture.as_ref().unwrap().vertex.as_ref().unwrap().axis,
                    Some(axis)
                );
                let g = e.gesture.as_ref().unwrap().vertex.as_ref().unwrap();
                return (g.initial, g.normal);
            }
        }
        panic!("Could not hit axis {axis}");
    }
    #[test]
    fn brush_vertex_selection_visibility_and_layout() {
        let mut e = editor();
        activate(&mut e);
        let r = rect(&e);
        assert!(e.vertex_visible([-1., 1., -1.], r, false));
        assert!(!e.vertex_visible([1., -1., 1.], r, false));
        assert!(!e.vertex_visible([-4., 3., -10.], r, false));
        select(&mut e, [-1., 1., -1.]);
        e.vertex_modifiers(true);
        select(&mut e, [1., 1., -1.]);
        assert_eq!(e.vertex.selected.len(), 2);
        let pixel = e.project([1., 1., -1.], r).unwrap();
        click(&mut e, pixel);
        assert_eq!(e.vertex.selected.len(), 1);
        e.vertex_modifiers(false);
        // A second solid in front of the brush hides handles as well as rendered surfaces.
        e.doc.insert(Brush::cuboid(
            0,
            [-5., -3., -4.],
            [5., 5., -3.],
            "brick.png",
        ));
        assert!(!e.vertex_visible([-1., 1., -1.], r, false));
        // Empty clicks clear selection, and another brush switches the active source.
        click(&mut e, (790, 520));
        assert!(e.vertex.selected.is_empty());
        e.key(Key::Space, false, &textures());
        assert_eq!(rect(&e).2, 800);
        e.key(Key::V, false, &textures());
        assert!(!e.vertex.mode);
        assert!(e.vertex.points.is_empty());
        assert!(!e.dirty() || e.doc.brushes.len() == 2);
    }
    #[test]
    fn brush_vertex_free_drag_history_snap_cancel_invalid_release() {
        let mut e = editor();
        activate(&mut e);
        select(&mut e, [-1., 1., -1.]);
        let original = e.doc.clone();
        let r = rect(&e);
        let pixel = e.project([-1., 1., -1.], r).unwrap();
        e.pointer(pixel);
        e.mouse(MouseButton::Left, true, false, &textures());
        e.pointer(pixel);
        assert_eq!(e.doc, original);
        e.pointer((pixel.0 - 1, pixel.1 - 1));
        assert_eq!(e.doc, original);
        let yaw = e.camera.yaw;
        e.key(Key::W, false, &textures());
        e.wheel(1.);
        assert_eq!(e.camera.yaw, yaw);
        e.pointer((pixel.0 - 25, pixel.1 - 20));
        assert_ne!(e.doc, original, "{}", e.status);
        let edited = e.doc.clone();
        e.pointer((pixel.0 - 25, pixel.1 - 20));
        assert_eq!(e.doc, edited);
        e.save();
        assert!(e.status.contains("before saving"));
        assert!(e.execute("save", &textures()).is_err());
        e.mouse(MouseButton::Left, false, false, &textures());
        assert_eq!(e.undo.len(), 1);
        e.key(Key::Z, true, &textures());
        assert_eq!(e.doc, original);
        assert!(!e.dirty());
        assert!(e.vertex.points.is_empty());
        // A click, Escape and invalid final pointer preserve the existing redo stack.
        activate(&mut e);
        select(&mut e, [-1., 1., -1.]);
        assert_eq!(e.redo.len(), 1);
        e.pointer(pixel);
        e.mouse(MouseButton::Left, true, false, &textures());
        e.pointer((pixel.0 - 25, pixel.1 - 20));
        e.pointer((-1, -1));
        e.mouse(MouseButton::Left, false, false, &textures());
        assert_eq!(e.doc, original);
        assert_eq!(e.redo.len(), 1);
        assert!(e.undo.is_empty());
        activate(&mut e);
        select(&mut e, [-1., 1., -1.]);
        e.pointer(pixel);
        e.mouse(MouseButton::Left, true, false, &textures());
        e.pointer((pixel.0 - 25, pixel.1 - 20));
        e.interrupt();
        assert_eq!(e.doc, original);
        assert_eq!(e.redo.len(), 1);
        e.key(Key::Y, true, &textures());
        assert_eq!(e.doc, edited);
    }
    #[test]
    fn brush_vertex_axis_group_translation_and_alignment() {
        for axis in 0..3 {
            let mut e = editor();
            activate(&mut e);
            select(&mut e, [-1., 1., -1.]);
            e.vertex_modifiers(true);
            select(&mut e, [1., 1., -1.]);
            e.vertex_modifiers(false);
            let original = e.doc.clone();
            let selected: Vec<_> = e.vertex.selected.iter().copied().collect();
            let (initial, _) = start_axis(&mut e, axis);
            let mut target = initial;
            target[axis] += 1.;
            let pixel = e.project(target, rect(&e)).unwrap();
            e.pointer(pixel);
            assert!(
                e.gesture.as_ref().unwrap().vertex.as_ref().unwrap().valid,
                "{}",
                e.status
            );
            let delta = e.gesture.as_ref().unwrap().vertex.as_ref().unwrap().delta;
            assert!(delta[axis] >= 0.5, "{axis} {delta:?}");
            for i in 0..3 {
                if i != axis {
                    assert_eq!(delta[i], 0.);
                }
            }
            assert_eq!(
                e.doc.brushes[0],
                original.brushes[0].move_corners(&selected, delta).unwrap()
            );
            e.mouse(MouseButton::Left, false, false, &textures());
            assert_eq!(e.undo.len(), 1);
        }
        let mut e = editor();
        activate(&mut e);
        select(&mut e, [-1., 1., -1.]);
        e.camera.yaw = 0.;
        e.camera.pitch = 0.;
        let axes = e.vertex_axes(rect(&e));
        assert!(
            axes.iter()
                .any(|(axis, _, _, available)| *axis == 2 && !available)
        );
    }
    #[test]
    fn brush_vertex_workspace_save_reopen_preview_and_interruptions() {
        let t = textures();
        let mut e = editor();
        activate(&mut e);
        select(&mut e, [-1., 1., -1.]);
        let pixel = e.project([-1., 1., -1.], rect(&e)).unwrap();
        e.pointer(pixel);
        e.mouse(MouseButton::Left, true, false, &t);
        e.pointer((pixel.0 - 25, pixel.1 - 20));
        e.mouse(MouseButton::Left, false, false, &t);
        // The selected edited handle is reconciled through the new hull ordering.
        assert_eq!(e.vertex.selected.len(), 1);
        e.frame_selection();
        let mut frame = vec![0; 800 * 600 * 4];
        e.render(&mut frame, (800, 600), &t);
        assert_eq!(e.cache_doc.as_ref(), Some(&e.doc));
        assert_eq!(e.polygons[0].len(), e.doc.brushes[0].faces.len());
        if let Ok(path) = std::env::var("BELLA_VERTEX_FRAME") {
            e.set_workspace_size((1280, 960));
            e.frame_selection();
            let mut frame = vec![0; 1280 * 960 * 4];
            e.render(&mut frame, (1280, 960), &t);
            image::save_buffer(path, &frame, 1280, 960, image::ColorType::Rgba8).unwrap();
        }
        let path = std::env::temp_dir().join(format!(
            "bella-vertex-roundtrip-{}.bbrush",
            std::process::id()
        ));
        e.path = path.clone();
        e.save();
        assert!(!e.dirty());
        let (loaded, legacy) = Document::load(&path, &t).unwrap();
        assert!(!legacy);
        assert_eq!(loaded, e.doc);
        assert!(loaded.brushes[0].faces.len() > 6);
        assert_eq!(loaded.scene(&t).batches[0].tris.len(), 12);
        assert!(!loaded.clear_at([0.; 3]));
        assert!(loaded.clear_at([20.; 3]));
        let mut app =
            crate::app::App::brush_with_textures(Extent::default(), path.clone(), t).unwrap();
        assert_eq!(
            app.handle_key(Key::Tab, winit::event::ElementState::Pressed, false),
            crate::app::HostAction::Capture
        );
        assert_eq!(
            app.builder.as_ref().unwrap().scene.batches[0].tris.len(),
            loaded.scene(&textures()).batches[0].tris.len()
        );
        std::fs::remove_file(path).unwrap();
        // Mode/layout/history commands cancel frozen-view previews before acting.
        for key in [
            Key::V,
            Key::F,
            Key::Space,
            Key::Home,
            Key::Delete,
            Key::Key2,
            Key::F2,
        ] {
            let mut e = editor();
            activate(&mut e);
            select(&mut e, [-1., 1., -1.]);
            let before = e.doc.clone();
            let pixel = e.project([-1., 1., -1.], rect(&e)).unwrap();
            e.pointer(pixel);
            e.mouse(MouseButton::Left, true, false, &textures());
            e.pointer((pixel.0 - 25, pixel.1 - 20));
            e.key(key, false, &textures());
            assert!(e.gesture.is_none());
            if key != Key::Delete {
                assert_eq!(e.doc, before);
                assert!(e.undo.is_empty());
            }
        }
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::tests::{activate, click, editor, rect, select, start_axis, textures};
    use super::*;
    #[test]
    fn brush_vertex_invalid_geometry_release_restores_and_letterbox_hits() {
        let mut e = editor();
        activate(&mut e);
        select(&mut e, [-1., 1., -1.]);
        let before = e.doc.clone();
        let (initial, _) = start_axis(&mut e, 0);
        let mut target = initial;
        target[0] -= 0.5;
        e.pointer(e.project(target, rect(&e)).unwrap());
        assert_ne!(e.doc, before);
        let last_valid = e.doc.clone();
        target[0] = initial[0] + 2.;
        e.pointer(e.project(target, rect(&e)).unwrap());
        assert!(
            !e.gesture.as_ref().unwrap().vertex.as_ref().unwrap().valid,
            "{}",
            e.status
        );
        assert_eq!(e.doc, last_valid);
        assert!(e.status.contains("merges"));
        e.mouse(MouseButton::Left, false, false, &textures());
        assert_eq!(e.doc, before);
        assert!(e.undo.is_empty());
        assert!(!e.dirty());
        activate(&mut e);
        select(&mut e, [-1., 1., -1.]);
        for maximized in [false, true] {
            if maximized {
                e.key(Key::Space, false, &textures());
            }
            let r = rect(&e);
            let pixel = e.project([-1., 1., -1.], r).unwrap();
            for size in [(1280, 960), (1921, 1081), (901, 1201)] {
                let extent = Extent::default();
                let viewport =
                    crate::presentation::fit(extent, winit::dpi::PhysicalSize::new(size.0, size.1));
                let physical = (
                    viewport[0] as f64 + (pixel.0 as f64 + 0.5) * viewport[2] as f64 / 800.,
                    viewport[1] as f64 + (pixel.1 as f64 + 0.5) * viewport[3] as f64 / 600.,
                );
                let mapped =
                    crate::presentation::frame_position(extent, viewport, physical.0, physical.1)
                        .unwrap();
                assert_eq!(mapped, pixel);
                e.pointer(mapped);
                assert!(e.vertex_hit(r).is_some());
            }
        }
        // Identical projected handles use their stable local index as the final tie break.
        let r = rect(&e);
        let p = [-1., 1., -1.];
        e.vertex.points = vec![p, p];
        e.vertex.selected.clear();
        e.pointer(e.project(p, r).unwrap());
        assert_eq!(e.vertex_hit(r), Some(0));
        click(&mut e, (r.0 + r.2 - 5, r.1 + r.3 - 5));
        assert!(e.vertex.selected.is_empty());
    }
    #[test]
    fn brush_vertex_host_resize_focus_suspend_and_preview_cancel() {
        for interruption in 0..4 {
            let t = textures();
            let path = std::env::temp_dir().join(format!(
                "vertex-host-{}-{interruption}.bbrush",
                std::process::id()
            ));
            let source = editor().doc;
            source.save(&path).unwrap();
            let mut app =
                crate::app::App::brush_with_textures(Extent::default(), path.clone(), textures())
                    .unwrap();
            let e = app.builder.as_mut().unwrap().brush.as_mut().unwrap();
            *e = editor();
            activate(e);
            select(e, [-1., 1., -1.]);
            let pixel = e.project([-1., 1., -1.], rect(e)).unwrap();
            e.pointer(pixel);
            e.mouse(MouseButton::Left, true, false, &t);
            e.pointer((pixel.0 - 25, pixel.1 - 20));
            assert_ne!(e.doc, source);
            match interruption {
                0 => {
                    app.handle_window_event(&winit::event::WindowEvent::Resized(
                        winit::dpi::PhysicalSize::new(1280, 960),
                    ));
                }
                1 => {
                    app.handle_window_event(&winit::event::WindowEvent::Focused(false));
                }
                2 => {
                    app.suspend_navigation();
                }
                _ => {
                    app.handle_key(Key::Tab, winit::event::ElementState::Pressed, false);
                }
            }
            let e = app.builder.as_ref().unwrap().brush.as_ref().unwrap();
            assert_eq!(e.doc, source);
            assert!(e.gesture.is_none());
            assert!(e.undo.is_empty());
            assert!(!e.dirty());
            std::fs::remove_file(path).unwrap();
        }
    }
}

#[cfg(test)]
mod expanded_tests {
    use super::tests::{activate, editor, rect, select, textures};
    use super::*;
    #[test]
    fn brush_vertex_expanded_odd_resolution_drag_and_resize() {
        for maximized in [false, true] {
            let mut e = editor();
            e.set_workspace_size((1365, 767));
            if maximized {
                let r = rect(&e);
                e.pointer((r.0 + 20, r.1 + 20));
                e.key(Key::Space, false, &textures());
            }
            activate(&mut e);
            select(&mut e, [-1., 1., -1.]);
            let source = e.doc.clone();
            let pixel = e.project([-1., 1., -1.], rect(&e)).unwrap();
            assert!(maximized || pixel.0 > 800);
            e.pointer(pixel);
            e.mouse(MouseButton::Left, true, false, &textures());
            e.pointer(pixel);
            assert_eq!(e.doc, source);
            e.pointer((pixel.0 - 25, pixel.1 - 20));
            assert_ne!(e.doc, source, "{}", e.status);
            e.set_workspace_size((1600, 1000));
            assert_eq!(e.doc, source);
            assert!(e.undo.is_empty());
            assert!(e.gesture.is_none());
            assert!(!e.dirty());
        }
    }
}

#[cfg(test)]
mod splice_tests {
    use super::tests::{activate, click, editor, rect, select, start_axis, textures};
    use super::*;

    #[test]
    fn splice_neighbor_drag_preserves_all_points_through_history_and_save() {
        let mut e = editor();
        activate(&mut e);
        let splice = [0., 1., -1.];
        e.insert_splice(splice);
        let before = e.doc.clone();
        let original = [1., 1., -1.];
        select(&mut e, original);
        let (mut target, _) = start_axis(&mut e, 1);
        target[1] += 0.5;
        e.pointer(e.project(target, rect(&e)).unwrap());
        let drag = e.gesture.as_ref().unwrap().vertex.as_ref().unwrap();
        assert!(drag.valid, "{}", e.status);
        let delta = drag.delta;
        assert!(delta[1] >= 0.5);
        let expected: Vec<_> = before.brushes[0]
            .corners()
            .unwrap()
            .iter()
            .map(|c| {
                if c.point == original {
                    add(c.point, delta)
                } else {
                    c.point
                }
            })
            .collect();
        for p in &expected {
            assert!(
                e.vertex
                    .points
                    .iter()
                    .any(|q| dot(sub(*p, *q), sub(*p, *q)) < EPS * EPS)
            );
        }
        assert_eq!(e.vertex.points.len(), expected.len());
        assert!(e.vertex.points.contains(&splice));
        e.mouse(MouseButton::Left, false, false, &textures());
        assert_eq!(e.undo.len(), 2);
        assert_eq!(e.vertex.selected.len(), 1);
        let edited = e.doc.clone();
        let encoded = edited.encode().unwrap();
        assert!(encoded.starts_with("BELLA_BRUSH 4\n"));
        assert_eq!(Document::decode(&encoded, &textures()).unwrap().0, edited);
        e.key(Key::Z, true, &textures());
        assert_eq!(e.doc, before);
        e.key(Key::Y, true, &textures());
        assert_eq!(e.doc, edited);
        e.set_workspace_size((1280, 960));
        e.frame_selection();
        let mut frame = vec![0; 1280 * 960 * 4];
        e.render(&mut frame, (1280, 960), &textures());
        assert_eq!(
            e.scene.batches[0].tris.len(),
            edited.brushes[0].topology.len()
        );
        if let Ok(path) = std::env::var("BELLA_CONNECTED_FRAME") {
            image::save_buffer(path, &frame, 1280, 960, image::ColorType::Rgba8).unwrap();
        }
    }

    #[test]
    fn splice_geometry_roundtrip_transform_clip_and_move() {
        let source = Brush::cuboid(1, [-1.; 3], [1.; 3], "brick.png");
        let point = [0., 1., -1.];
        let spliced = source.splice_edge(point).unwrap();
        assert_eq!(spliced.corners().unwrap().len(), 9);
        assert_eq!(spliced.polygons().unwrap().len(), 6);
        assert_eq!(spliced.bounds().unwrap(), source.bounds().unwrap());
        assert!(spliced.splice_edge(point).is_err());
        assert!(source.splice_edge([0.; 3]).is_err());
        assert!(source.splice_edge([0., 1., 0.]).is_err());
        assert!(source.splice_edge([f64::NAN; 3]).is_err());
        let index = spliced
            .corners()
            .unwrap()
            .iter()
            .position(|c| c.point == point)
            .unwrap();
        let moved = spliced.move_corners(&[index], [0., 0.5, -0.5]).unwrap();
        assert_eq!(moved.corners().unwrap().len(), 9);
        assert!(
            moved.corners().unwrap().iter().any(|c| dot(
                sub(c.point, [0., 1.5, -1.5]),
                sub(c.point, [0., 1.5, -1.5])
            ) < EPS * EPS)
        );
        let inward = spliced.move_corners(&[index], [0., -0.5, 0.5]).unwrap();
        assert_eq!(inward.corners().unwrap().len(), 9);
        let along = spliced.move_corners(&[index], [0.5, 0., 0.]).unwrap();
        assert!(
            along
                .corners()
                .unwrap()
                .iter()
                .any(|c| c.point == [0.5, 1., -1.])
        );
        let mut transformed = spliced.clone();
        transformed
            .transform([2., 0., 0.], [2., 1., 1.], 1, 90., [0.; 3])
            .unwrap();
        assert_eq!(transformed.corners().unwrap().len(), 9);
        let clipped = spliced
            .clip(Face::new(0, [0., 1., 0.], 0., "brick.png"))
            .unwrap();
        assert!(clipped.edge_points.is_empty());
        let mut doc = Document::empty();
        doc.insert(spliced);
        let encoded = doc.encode().unwrap();
        assert!(encoded.starts_with("BELLA_BRUSH 3\n"));
        assert_eq!(Document::decode(&encoded, &textures()).unwrap().0, doc);
        assert!(
            Document::decode(
                &encoded.replace("vertex 0 1 -1", "vertex 0 0 0"),
                &textures()
            )
            .is_err()
        );
        assert!(
            Document::decode(
                &encoded.replace("BELLA_BRUSH 3", "BELLA_BRUSH 2"),
                &textures()
            )
            .is_err()
        );
    }

    #[test]
    fn splice_click_history_drag_and_hidden_edges() {
        let mut e = editor();
        activate(&mut e);
        let before = e.doc.clone();
        e.modifiers(false, true);
        e.key(Key::S, false, &textures());
        e.modifiers(false, false);
        assert!(e.vertex.splice);
        let p = [0., 1., -1.];
        let pixel = e.project(p, rect(&e)).unwrap();
        e.pointer(pixel);
        assert_eq!(e.splice_hit(rect(&e)), Some(p));
        click(&mut e, pixel);
        assert_eq!(e.vertex.points.len(), 9);
        assert_eq!(e.vertex.selected.len(), 1);
        assert_eq!(e.undo.len(), 1);
        assert!(e.dirty());
        let spliced = e.doc.clone();
        e.key(Key::Z, true, &textures());
        assert_eq!(e.doc, before);
        e.key(Key::Y, true, &textures());
        assert_eq!(e.doc, spliced);
        let center = e.project([0.; 3], rect(&e)).unwrap();
        click(&mut e, center);
        e.modifiers(false, true);
        e.key(Key::S, false, &textures());
        e.modifiers(false, false);
        assert!(!e.vertex.splice);
        select(&mut e, p);
        let (mut target, _) = start_axis(&mut e, 1);
        target[1] += 0.5;
        e.pointer(e.project(target, rect(&e)).unwrap());
        assert_ne!(e.doc, spliced, "{}", e.status);
        e.key(Key::Escape, false, &textures());
        assert_eq!(e.doc, spliced);
        let center = e.project([0.; 3], rect(&e)).unwrap();
        click(&mut e, center);
        e.doc.insert(Brush::cuboid(
            0,
            [-5., -3., -4.],
            [5., 5., -3.],
            "brick.png",
        ));
        e.pointer(pixel);
        assert!(e.splice_hit(rect(&e)).is_none());
    }
}
