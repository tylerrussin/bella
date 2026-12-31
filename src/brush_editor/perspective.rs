//! Perspective tools freeze their drag plane, source geometry and viewport at pointer-down.
use super::workplane::Workplane;
use super::*;

#[derive(Clone)]
pub(super) struct PerspectiveDrag {
    tool: Tool,
    rect: Rect,
    normal: V,
    initial: V,
    anchor: V,
    axis: Option<usize>,
    pivot: V,
    sign: V,
    centered: bool,
    bounds: Option<(V, V)>,
    selection: BTreeSet<u64>,
    snap: f64,
    depth: f64,
    angle_step: f64,
    plane: Option<Workplane>,
    valid: bool,
}
fn hit_plane(o: V, d: V, point: V, normal: V) -> Option<V> {
    let denominator = dot(d, normal);
    if denominator.abs() < 1e-6 {
        return None;
    }
    let t = dot(sub(point, o), normal) / denominator;
    (t.is_finite() && t > 0.).then(|| add(o, mul(d, t)))
}
fn segment_distance(p: (i32, i32), a: (i32, i32), b: (i32, i32)) -> (f64, f64) {
    let d = [(b.0 - a.0) as f64, (b.1 - a.1) as f64];
    let v = [(p.0 - a.0) as f64, (p.1 - a.1) as f64];
    let length = d[0] * d[0] + d[1] * d[1];
    if length < 1. {
        return (f64::INFINITY, 0.);
    }
    let t = ((v[0] * d[0] + v[1] * d[1]) / length).clamp(0., 1.);
    (
        (v[0] - t * d[0]).powi(2) + (v[1] - t * d[1]).powi(2),
        t * length.sqrt(),
    )
}
impl BrushEditor {
    fn tool_ray(&self, pixel: (i32, i32), r: Rect) -> (V, V) {
        let forward = self.tool_forward();
        let right = unit(cross([0., 1., 0.], forward));
        let up = cross(forward, right);
        let x =
            (2. * (pixel.0 as f64 + 0.5 - r.0 as f64) / r.2 as f64 - 1.) * r.2 as f64 / r.3 as f64;
        let y = 1. - 2. * (pixel.1 as f64 + 0.5 - r.1 as f64) / r.3 as f64;
        let p = self.camera.position;
        (
            [p.x as f64, p.y as f64, p.z as f64],
            unit(add(add(forward, mul(right, x)), mul(up, y))),
        )
    }
    fn tool_forward(&self) -> V {
        let f = self.camera.look_direction();
        [f.x as f64, f.y as f64, f.z as f64]
    }
    fn tool_visible(&self, point: V, r: Rect, ignore_selected: bool) -> bool {
        let Some(pixel) = self.project(point, r) else {
            return false;
        };
        if !r.contains(pixel.0, pixel.1) {
            return false;
        }
        let c = self.camera.position;
        let origin = [c.x as f64, c.y as f64, c.z as f64];
        let v = sub(point, origin);
        let distance = dot(v, v).sqrt();
        distance > EPS
            && self
                .doc
                .brushes
                .iter()
                .filter(|b| !ignore_selected || !self.selected.contains(&b.id))
                .all(|b| {
                    b.ray(origin, mul(v, 1. / distance))
                        .is_none_or(|(t, _)| t >= distance - EPS * 8.)
                })
    }
    fn tool_pivot(&self, bounds: (V, V)) -> V {
        let mut pivot = mul(add(bounds.0, bounds.1), 0.5);
        if self.tool == Tool::Rotate
            && self
                .doc
                .brushes
                .iter()
                .any(|b| self.selected.contains(&b.id) && b.class == Classification::Architectural)
        {
            for i in 0..3 {
                pivot[i] = self
                    .doc
                    .grid
                    .snap_coordinate(pivot[i], i, self.doc.grid.spacing);
            }
        }
        pivot
    }
    fn tool_segments(&self, r: Rect) -> Vec<(usize, V, V, bool)> {
        let Some(bounds) = self.selection_bounds() else {
            return vec![];
        };
        let pivot = self.tool_pivot(bounds);
        if !self.tool_visible(pivot, r, true) {
            return vec![];
        }
        let c = self.camera.position;
        let depth = dot(
            sub(pivot, [c.x as f64, c.y as f64, c.z as f64]),
            self.tool_forward(),
        );
        let length = depth * 120. / r.3 as f64;
        let mut result = vec![];
        for axis in 0..3 {
            if self.tool == Tool::Rotate {
                let a = (axis + 1) % 3;
                let b = (axis + 2) % 3;
                let point = |i: usize| {
                    let angle = i as f64 * std::f64::consts::TAU / 64.;
                    let mut p = pivot;
                    p[a] += angle.cos() * length;
                    p[b] += angle.sin() * length;
                    p
                };
                for i in 0..64 {
                    result.push((axis, point(i), point(i + 1), true));
                }
            } else {
                let mut end = pivot;
                end[axis] += length;
                result.push((axis, pivot, end, self.tool_forward()[axis].abs() < 0.98));
            }
        }
        result
    }
    fn tool_axis_hit(&self, r: Rect) -> Option<(usize, bool)> {
        self.tool_segments(r)
            .into_iter()
            .filter_map(|(axis, a, b, available)| {
                let (a, b) = self.project(a, r).zip(self.project(b, r))?;
                let (distance, along) = segment_distance(self.pointer, a, b);
                (distance <= 36. && (self.tool == Tool::Rotate || along > 10.))
                    .then_some((axis, available, distance))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))
            .map(|(a, b, _)| (a, b))
    }
    fn resize_corners(&self, r: Rect) -> Vec<(V, V)> {
        let Some((lo, hi)) = self.selection_bounds() else {
            return vec![];
        };
        (0..8)
            .filter_map(|bits| {
                let corner =
                    std::array::from_fn(|i| if bits & (1 << i) == 0 { lo[i] } else { hi[i] });
                let pivot =
                    std::array::from_fn(|i| if bits & (1 << i) == 0 { hi[i] } else { lo[i] });
                self.tool_visible(corner, r, false)
                    .then_some((corner, pivot))
            })
            .collect()
    }
    fn resize_corner_hit(&self, r: Rect) -> Option<(V, V)> {
        self.resize_corners(r)
            .into_iter()
            .filter_map(|(corner, pivot)| {
                let p = self.project(corner, r)?;
                let distance = ((p.0 - self.pointer.0) as f64).powi(2)
                    + ((p.1 - self.pointer.1) as f64).powi(2);
                (distance <= 64.).then_some((corner, pivot, distance))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(a, b, _)| (a, b))
    }
    pub(super) fn perspective_mouse(&mut self, r: Rect, textures: &[Texture]) {
        let (o, ray) = self.tool_ray(self.pointer, r);
        let mut axis = None;
        let mut corner = None;
        let mut plane = None;
        let mut bounds = None;
        let mut pivot = [0.; 3];
        let mut sign = [1.; 3];
        let mut centered = true;
        let anchor;
        if self.tool == Tool::Box {
            let p = self
                .model
                .plane
                .clone()
                .unwrap_or_else(|| Workplane::world(1, self.base));
            let Some(point) = p.hit(o, ray) else {
                self.status =
                    "Box: aim below the horizon at the floor or choose a workplane".into();
                return;
            };
            anchor = point;
            plane = Some(p);
        } else {
            if self.tool == Tool::Resize {
                corner = self.resize_corner_hit(r);
            }
            if corner.is_none() {
                if let Some((a, available)) = self.tool_axis_hit(r) {
                    if !available {
                        self.status =
                            "Axis unavailable: turn the camera away from this axis".into();
                        return;
                    }
                    axis = Some(a);
                }
            }
            let hit = self
                .doc
                .brushes
                .iter()
                .filter_map(|b| b.ray(o, ray).map(|(t, _)| (t, b.id)))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            if corner.is_none() && axis.is_none() {
                let Some((_, id)) = hit else {
                    self.status =
                        "Click an object to drag, or select it and use the colored handles".into();
                    return;
                };
                if !self.selected.contains(&id) {
                    self.selected.clear();
                    self.selected.insert(id);
                    self.face = None;
                    if !self.member_mode && !self.face_mode {
                        if let Some(group) =
                            self.doc.groups.iter().find(|g| g.members.contains(&id))
                        {
                            self.selected.extend(&group.members);
                        }
                    }
                }
            }
            let Some(box_bounds) = self.selection_bounds() else {
                self.status = "Select an object first".into();
                return;
            };
            bounds = Some(box_bounds);
            pivot = self.tool_pivot(box_bounds);
            if let Some((point, opposite)) = corner {
                anchor = point;
                pivot = opposite;
                centered = false;
                sign = std::array::from_fn(|i| if point[i] > opposite[i] { 1. } else { -1. });
            } else if axis.is_some() {
                anchor = pivot;
                if self.tool == Tool::Resize {
                    pivot = box_bounds.0;
                    centered = false;
                }
            } else {
                anchor = add(o, mul(ray, hit.unwrap().0));
                sign = std::array::from_fn(|i| if anchor[i] >= pivot[i] { 1. } else { -1. });
            }
        }
        let forward = self.tool_forward();
        let normal = if let Some(p) = &plane {
            p.n
        } else if self.tool != Tool::Rotate && axis.is_some() {
            let a = axis.unwrap();
            let mut direction = [0.; 3];
            direction[a] = 1.;
            let n = sub(forward, mul(direction, forward[a]));
            if dot(n, n) < 0.0396 {
                self.status = "Axis unavailable: turn the camera away from this axis".into();
                return;
            }
            unit(n)
        } else {
            forward
        };
        let Some(initial) = hit_plane(o, ray, anchor, normal) else {
            self.status = "Pointer is parallel to the drag plane; turn the camera".into();
            return;
        };
        let architecture = self
            .doc
            .brushes
            .iter()
            .any(|b| self.selected.contains(&b.id) && b.class == Classification::Architectural);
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
            vertex: None,
            perspective: Some(PerspectiveDrag {
                tool: self.tool,
                rect: r,
                normal,
                initial,
                anchor,
                axis,
                pivot,
                sign,
                centered,
                bounds,
                selection: self.selected.clone(),
                snap: self.snap,
                depth: self.depth,
                angle_step: if architecture { 90. } else { 5. },
                plane,
                valid: true,
            }),
        });
        self.status = match self.tool {
            Tool::Box => format!(
                "Box: drag a footprint | height {} | release commits | Escape cancels",
                self.depth
            ),
            Tool::Rotate => format!(
                "Rotate: drag left/right | {} degree steps | colored rings choose X/Y/Z | Escape cancels",
                if architecture { 90 } else { 5 }
            ),
            Tool::Resize => {
                "Resize: drag object or corner / X/Y/Z handles | release commits | Escape cancels"
                    .into()
            }
            _ => "Move: drag object freely or use X/Y/Z handles | release commits | Escape cancels"
                .into(),
        };
    }
    pub(super) fn perspective_pointer(&mut self, g: &Gesture, p: (i32, i32)) {
        let drag = g.perspective.as_ref().unwrap();
        let result: Result<(Document, String), String> = (|| {
            if !self.view_at(p).is_some_and(|(v, r)| {
                v == 3
                    && (r.0, r.1, r.2, r.3) == (drag.rect.0, drag.rect.1, drag.rect.2, drag.rect.3)
            }) {
                return Err("Pointer outside frozen Perspective view".into());
            }
            let (o, ray) = self.tool_ray(p, drag.rect);
            let point = hit_plane(o, ray, drag.anchor, drag.normal)
                .ok_or("Pointer is parallel to the drag plane")?;
            let delta: V = std::array::from_fn(|i| {
                if drag.axis.is_none_or(|a| a == i) {
                    g.before
                        .grid
                        .snap_delta(point[i] - drag.initial[i], drag.snap)
                } else {
                    0.
                }
            });
            let mut doc = g.before.clone();
            let mut message = format!("{:?}: delta {:.3?}", drag.tool, delta);
            if let Some(plane) = &drag.plane {
                let snap = |p: V| {
                    let snapped = if self.model.prop {
                        Some(plane.projected_snap(&g.before.grid, p, drag.snap))
                    } else {
                        plane.snapped(&g.before.grid, p, drag.snap)
                    };
                    snapped
                        .map(|p| plane.local(p))
                        .ok_or("No compatible world-grid point on this workplane")
                };
                let a = snap(drag.initial)?;
                let b = snap(point)?;
                let lo = [a[0].min(b[0]), a[1].min(b[1])];
                let hi = [a[0].max(b[0]), a[1].max(b[1])];
                if hi[0] - lo[0] >= EPS && hi[1] - lo[1] >= EPS {
                    let points = [
                        plane.point(lo[0], lo[1]),
                        plane.point(hi[0], lo[1]),
                        plane.point(hi[0], hi[1]),
                        plane.point(lo[0], hi[1]),
                    ];
                    let class = if self.model.prop {
                        Classification::Prop
                    } else {
                        Classification::Architectural
                    };
                    let brush = crate::brush::modeling::extrude(
                        &points,
                        plane.n,
                        drag.depth,
                        &g.material,
                        class,
                    )?;
                    doc.insert(brush);
                    message = format!(
                        "Box: {:.3} x {:.3} x {:.3}",
                        hi[0] - lo[0],
                        hi[1] - lo[1],
                        drag.depth
                    );
                }
            } else {
                let mut scale = [1.; 3];
                let mut translation = [0.; 3];
                let mut degrees = 0.;
                let mut axis = 1;
                match drag.tool {
                    Tool::Move => translation = delta,
                    Tool::Resize => {
                        let (lo, hi) = drag.bounds.unwrap();
                        for i in 0..3 {
                            let dimension = hi[i] - lo[i]
                                + delta[i] * drag.sign[i] * if drag.centered { 2. } else { 1. };
                            if dimension < drag.snap - EPS {
                                return Err("Resize would collapse the object; drag outward".into());
                            }
                            scale[i] = dimension / (hi[i] - lo[i]);
                        }
                        message = format!("Resize: scale {:.3?}", scale);
                    }
                    Tool::Rotate => {
                        axis = drag.axis.unwrap_or(1);
                        degrees = ((p.0 - g.start_pixel.0) as f64 / drag.angle_step).round()
                            * drag.angle_step;
                        message = format!("Rotate {}: {} degrees", ["X", "Y", "Z"][axis], degrees);
                    }
                    _ => return Err("Unsupported Perspective tool".into()),
                }
                if translation != [0.; 3] || scale != [1.; 3] || degrees != 0. {
                    for brush in &mut doc.brushes {
                        if drag.selection.contains(&brush.id) {
                            brush.transform(translation, scale, axis, degrees, drag.pivot)?;
                        }
                    }
                }
            }
            doc.accept_from(&g.before)?;
            Ok((doc, message))
        })();
        match result {
            Ok((doc, message)) => {
                self.doc = doc;
                self.gesture
                    .as_mut()
                    .unwrap()
                    .perspective
                    .as_mut()
                    .unwrap()
                    .valid = true;
                self.status = format!("{message} | release commits | Escape cancels");
            }
            Err(error) => {
                self.gesture
                    .as_mut()
                    .unwrap()
                    .perspective
                    .as_mut()
                    .unwrap()
                    .valid = false;
                self.status = format!("Invalid {:?}: {error}; release cancels", drag.tool);
            }
        }
    }
    pub(super) fn perspective_finish(&mut self, g: Gesture) {
        let drag = g.perspective.as_ref().unwrap();
        if !drag.valid {
            self.doc = g.before;
            self.status = "Invalid final Perspective edit cancelled".into();
            return;
        }
        let tool = drag.tool;
        let created = (tool == Tool::Box && self.doc.next_id != g.before.next_id)
            .then(|| self.doc.brushes.last().unwrap().id);
        let changed = self.commit(g.before);
        if let Some(id) = created {
            if changed {
                self.selected.clear();
                self.selected.insert(id);
                self.face = None;
            }
        }
        self.status = if changed {
            format!("{tool:?} finished | drag again | Ctrl+Z undo")
        } else {
            "No change".into()
        };
    }
    pub(super) fn draw_perspective_tools(&self, c: &mut Canvas<'_>, r: Rect, depth: &[f32]) {
        if self.vertex.mode || self.model.sketch.is_some() || self.model.operation.is_some() {
            return;
        }
        if self.tool == Tool::Box {
            let plane = self
                .model
                .plane
                .clone()
                .unwrap_or_else(|| Workplane::world(1, self.base));
            let (o, d) = self.tool_ray(self.pointer, r);
            let focus = plane
                .hit(o, d)
                .filter(|_| r.contains(self.pointer.0, self.pointer.1))
                .unwrap_or(plane.origin);
            let spacing = self.doc.grid.display_increment(self.snap, 1.);
            let patch = self.grid_patch(&plane, focus, spacing, 8);
            self.draw_grid_patch(c, 3, r, &patch, [45, 65, 80, 255], Some(depth));
            if let Some(p) = plane
                .hit(o, d)
                .filter(|_| r.contains(self.pointer.0, self.pointer.1))
                .and_then(|p| {
                    if self.model.prop {
                        Some(plane.projected_snap(&self.doc.grid, p, self.snap))
                    } else {
                        plane.snapped(&self.doc.grid, p, self.snap)
                    }
                })
            {
                if let Some((x, y)) = self.project(p, r) {
                    super::workspace::line(c, (x - 5, y), (x + 5, y), r, ACCENT);
                    super::workspace::line(c, (x, y - 5), (x, y + 5), r, ACCENT);
                }
            }
            c.text(
                r.0 + 8,
                r.1 + 24,
                &format!("BOX: DRAG ON GRID | HEIGHT {}", self.depth),
                1,
                ACCENT,
            );
            return;
        }
        if !matches!(self.tool, Tool::Move | Tool::Resize | Tool::Rotate) {
            return;
        }
        let colors = [
            [255, 100, 100, 255],
            [100, 255, 140, 255],
            [110, 170, 255, 255],
        ];
        for (axis, a, b, available) in self.tool_segments(r) {
            if let Some((a, b)) = self.project(a, r).zip(self.project(b, r)) {
                let color = if available { colors[axis] } else { MUTED };
                super::workspace::line(c, a, b, r, color);
                if self.tool != Tool::Rotate && r.contains(b.0, b.1) && r.contains(b.0 + 8, b.1 + 8)
                {
                    c.text(b.0, b.1, ["X", "Y", "Z"][axis], 1, color);
                }
            }
        }
        if self.tool == Tool::Resize {
            for (corner, _) in self.resize_corners(r) {
                if let Some((x, y)) = self.project(corner, r) {
                    if r.contains(x - 4, y - 4) && r.contains(x + 4, y + 4) {
                        c.rect(x - 4, y - 4, 8, 8, ACCENT);
                    }
                }
            }
        }
        let architecture = self
            .doc
            .brushes
            .iter()
            .any(|b| self.selected.contains(&b.id) && b.class == Classification::Architectural);
        let rotation = format!(
            "ROTATE: LEFT/RIGHT | {} DEG | RINGS X/Y/Z",
            if architecture { 90 } else { 5 }
        );
        let label = match self.tool {
            Tool::Move => "MOVE: DRAG OBJECT OR X/Y/Z HANDLES",
            Tool::Resize => "RESIZE: DRAG OBJECT, CORNER OR X/Y/Z",
            _ => &rotation,
        };
        c.text(r.0 + 8, r.1 + 24, label, 1, ACCENT);
    }
}

#[cfg(test)]
mod tests {
    fn textures() -> Vec<Texture> {
        vec![Texture {
            name: "brick.png".into(),
            image: crate::loader::texture::Texture::from_rgba8(
                "perspective-test",
                1,
                1,
                vec![180, 120, 60, 255],
            )
            .unwrap(),
        }]
    }
    use super::*;
    fn editor() -> BrushEditor {
        let mut d = Document::empty();
        d.insert(Brush::cuboid(0, [-1.; 3], [1.; 3], "brick.png"));
        let mut e = BrushEditor::new(d, "/tmp/bella-perspective-tools-unused.bbrush".into(), true);
        e.set_model_panel(false);
        e.camera.position = vec([-4., 3., -6.]);
        e.camera.yaw = -(4f32 / 6.).atan();
        e.camera.pitch = -(3f32 / 52f32.sqrt()).atan();
        e
    }
    fn rect(e: &BrushEditor) -> Rect {
        e.views().into_iter().find(|(v, _)| *v == 3).unwrap().1
    }
    fn toolbar(e: &mut BrushEditor, tool: Tool) {
        let i = TOOLBAR_TOOLS.iter().position(|(t, _)| *t == tool).unwrap();
        let count = TOOLBAR_TOOLS.len();
        e.pointer((
            ((2 * i + 1) * e.workspace_size.0 as usize / (2 * count)) as i32,
            42,
        ));
        e.mouse(MouseButton::Left, true, false, &textures());
        e.mouse(MouseButton::Left, false, false, &textures());
        assert_eq!(e.tool, tool);
    }
    fn start(e: &mut BrushEditor, p: V) -> (i32, i32) {
        let pixel = e.project(p, rect(e)).unwrap();
        e.pointer(pixel);
        e.mouse(MouseButton::Left, true, false, &textures());
        assert!(
            e.gesture.as_ref().is_some_and(|g| g.perspective.is_some()),
            "{}",
            e.status
        );
        pixel
    }
    fn release(e: &mut BrushEditor) {
        e.mouse(MouseButton::Left, false, false, &textures());
    }
    fn axis(e: &mut BrushEditor, a: usize) {
        e.selected.insert(1);
        let candidate = e
            .tool_segments(rect(e))
            .into_iter()
            .filter(|(i, _, _, available)| *i == a && *available)
            .find_map(|(_, p, q, _)| {
                for t in [0.55, 0.7, 0.85] {
                    let point = add(p, mul(sub(q, p), t));
                    let pixel = e.project(point, rect(e))?;
                    e.pointer(pixel);
                    if e.tool_axis_hit(rect(e)) == Some((a, true))
                        && (e.tool != Tool::Resize || e.resize_corner_hit(rect(e)).is_none())
                    {
                        return Some(pixel);
                    }
                }
                None
            })
            .unwrap();
        e.pointer(candidate);
        e.mouse(MouseButton::Left, true, false, &textures());
        assert_eq!(
            e.gesture
                .as_ref()
                .unwrap()
                .perspective
                .as_ref()
                .unwrap()
                .axis,
            Some(a)
        );
    }
    fn near(a: V, b: V) {
        assert!(dot(sub(a, b), sub(a, b)) < EPS * EPS, "{a:?} != {b:?}");
    }
    #[test]
    fn perspective_box_toolbar_floor_workplane_history_and_reopen() {
        let mut e = editor();
        toolbar(&mut e, Tool::Box);
        let before = e.doc.clone();
        start(&mut e, [2., 0., -1.5]);
        e.pointer(e.project([4.5, 0., 1.5], rect(&e)).unwrap());
        assert_eq!(e.doc.brushes.len(), 2, "{}", e.status);
        release(&mut e);
        let (lo, hi) = e.doc.brushes[1].bounds().unwrap();
        near(lo, [2., 0., -1.5]);
        near(hi, [4.5, 2., 1.5]);
        assert_eq!(e.selected, BTreeSet::from([2]));
        assert_eq!(e.undo.len(), 1);
        let after = e.doc.clone();
        let text = after.encode().unwrap();
        assert_eq!(Document::decode(&text, &textures()).unwrap().0, after);
        e.key(Key::Z, true, &textures());
        assert_eq!(e.doc, before);
        e.key(Key::Y, true, &textures());
        assert_eq!(e.doc, after);
        e.model.plane = Some(Workplane::world(2, 3.));
        start(&mut e, [-1., 0., 3.]);
        e.pointer(e.project([1., 2., 3.], rect(&e)).unwrap());
        release(&mut e);
        let (lo, hi) = e.doc.brushes.last().unwrap().bounds().unwrap();
        near(lo, [-1., 0., 3.]);
        near(hi, [1., 2., 5.]);
        e.doc.validate_authoring().unwrap();
    }
    #[test]
    fn perspective_move_body_autoselect_and_three_axis_handles() {
        let mut e = editor();
        toolbar(&mut e, Tool::Move);
        let before = e.doc.clone();
        let pixel = start(&mut e, [-0.5, 0.5, -1.]);
        assert_eq!(e.selected, BTreeSet::from([1]));
        e.pointer((pixel.0 - 25, pixel.1 - 15));
        assert_ne!(e.doc, before, "{}", e.status);
        let (lo, hi) = e.doc.brushes[0].bounds().unwrap();
        near(sub(hi, lo), [2.; 3]);
        release(&mut e);
        assert_eq!(e.undo.len(), 1);
        for a in 0..3 {
            let mut e = editor();
            toolbar(&mut e, Tool::Move);
            axis(&mut e, a);
            let mut target = e
                .gesture
                .as_ref()
                .unwrap()
                .perspective
                .as_ref()
                .unwrap()
                .initial;
            target[a] += 1.;
            e.pointer(e.project(target, rect(&e)).unwrap());
            assert!(
                e.gesture
                    .as_ref()
                    .unwrap()
                    .perspective
                    .as_ref()
                    .unwrap()
                    .valid,
                "{}",
                e.status
            );
            let (lo, hi) = e.doc.brushes[0].bounds().unwrap();
            assert!(lo[a] > -0.5);
            for b in 0..3 {
                if a != b {
                    assert!((lo[b] + 1.).abs() < EPS);
                    assert!((hi[b] - 1.).abs() < EPS);
                }
            }
            release(&mut e);
            assert_eq!(e.undo.len(), 1);
        }
    }
    #[test]
    fn perspective_move_texture_lock_preview_history_duplicate_and_roundtrip() {
        let mut e = editor();
        for face in &mut e.doc.brushes[0].faces {
            face.mapping = Mapping {
                offset: [0.125, -0.25],
                scale: [0.5, -1.25],
                rotation: 23.,
            };
        }
        let before = e.doc.clone();
        toolbar(&mut e, Tool::Move);
        let pixel = start(&mut e, [-0.5, 0.5, -1.]);
        let check = |source: &Brush, moved: &Brush, delta: V| {
            for polygon in source.polygons().unwrap() {
                let a = &source.faces[polygon.face];
                let b = moved.faces.iter().find(|b| b.id == a.id).unwrap();
                for point in polygon.points {
                    let x = a.uv(point);
                    let y = b.uv(add(point, delta));
                    assert!((x.u - y.u).abs() < 1e-5);
                    assert!((x.v - y.v).abs() < 1e-5);
                }
            }
        };
        for offset in [(16, -8), (-25, -15), (30, 5)] {
            let p = (pixel.0 + offset.0, pixel.1 + offset.1);
            e.pointer(p);
            assert!(
                e.gesture
                    .as_ref()
                    .unwrap()
                    .perspective
                    .as_ref()
                    .unwrap()
                    .valid,
                "{}",
                e.status
            );
            let delta = sub(e.doc.brushes[0].bounds().unwrap().0, [-1.; 3]);
            check(&before.brushes[0], &e.doc.brushes[0], delta);
            let preview = e.doc.clone();
            e.pointer(p);
            assert_eq!(e.doc, preview);
        }
        release(&mut e);
        assert_eq!(e.undo.len(), 1);
        let after = e.doc.clone();
        assert_eq!(
            Document::decode(&after.encode().unwrap(), &textures())
                .unwrap()
                .0,
            after
        );
        e.key(Key::Z, true, &textures());
        assert_eq!(e.doc, before);
        e.key(Key::Y, true, &textures());
        assert_eq!(e.doc, after);
        e.key(Key::D, true, &textures());
        assert_eq!(e.doc.brushes.len(), 2);
        check(&after.brushes[0], &e.doc.brushes[1], [e.snap, 0., e.snap]);
    }

    #[test]
    fn perspective_resize_corner_anchor_and_axis_handles() {
        let mut e = editor();
        toolbar(&mut e, Tool::Resize);
        e.selected.insert(1);
        let corner = [1., 1., -1.];
        let opposite = [-1., -1., 1.];
        start(&mut e, corner);
        assert!(
            !e.gesture
                .as_ref()
                .unwrap()
                .perspective
                .as_ref()
                .unwrap()
                .centered
        );
        e.pointer(e.project(add(corner, [0.5, 0.5, -0.5]), rect(&e)).unwrap());
        assert!(
            e.gesture
                .as_ref()
                .unwrap()
                .perspective
                .as_ref()
                .unwrap()
                .valid,
            "{}",
            e.status
        );
        assert!(
            e.doc.brushes[0]
                .corners()
                .unwrap()
                .iter()
                .any(|c| dot(sub(c.point, opposite), sub(c.point, opposite)) < EPS * EPS)
        );
        assert_ne!(e.doc, e.gesture.as_ref().unwrap().before);
        release(&mut e);
        e.doc.validate_authoring().unwrap();
        for a in 0..3 {
            let mut e = editor();
            toolbar(&mut e, Tool::Resize);
            axis(&mut e, a);
            let mut target = e
                .gesture
                .as_ref()
                .unwrap()
                .perspective
                .as_ref()
                .unwrap()
                .initial;
            target[a] += 1.;
            e.pointer(e.project(target, rect(&e)).unwrap());
            assert!(
                e.gesture
                    .as_ref()
                    .unwrap()
                    .perspective
                    .as_ref()
                    .unwrap()
                    .valid,
                "{}",
                e.status
            );
            let (lo, hi) = e.doc.brushes[0].bounds().unwrap();
            near(lo, [-1.; 3]);
            assert!(hi[a] > 1.5);
            for b in 0..3 {
                if a != b {
                    assert!((hi[b] - 1.).abs() < EPS);
                }
            }
            release(&mut e);
            assert_eq!(e.undo.len(), 1);
        }
    }
    #[test]
    fn perspective_rotate_body_rings_grid_and_prop_steps() {
        let mut e = editor();
        e.doc.brushes[0] = Brush::cuboid(1, [-1., 0., -0.5], [1., 1., 0.5], "brick.png");
        toolbar(&mut e, Tool::Rotate);
        let before = e.doc.clone();
        let pixel = start(&mut e, [-0.5, 0.5, -0.5]);
        e.pointer((pixel.0 + 90, pixel.1));
        assert!(
            e.gesture
                .as_ref()
                .unwrap()
                .perspective
                .as_ref()
                .unwrap()
                .valid,
            "{}",
            e.status
        );
        let (lo, hi) = e.doc.brushes[0].bounds().unwrap();
        near(sub(hi, lo), [1., 1., 2.]);
        release(&mut e);
        assert_eq!(e.undo.len(), 1);
        e.key(Key::Z, true, &textures());
        assert_eq!(e.doc, before);
        for a in 0..3 {
            let mut e = editor();
            toolbar(&mut e, Tool::Rotate);
            axis(&mut e, a);
            let pixel = e.pointer;
            e.pointer((pixel.0 + 90, pixel.1));
            assert!(
                e.gesture
                    .as_ref()
                    .unwrap()
                    .perspective
                    .as_ref()
                    .unwrap()
                    .valid,
                "{}",
                e.status
            );
            release(&mut e);
            e.doc.validate_authoring().unwrap();
        }
        let mut e = editor();
        e.doc.brushes[0].class = Classification::Prop;
        toolbar(&mut e, Tool::Rotate);
        let pixel = start(&mut e, [-0.5, 0.5, -1.]);
        e.pointer((pixel.0 + 30, pixel.1));
        assert_eq!(
            e.gesture
                .as_ref()
                .unwrap()
                .perspective
                .as_ref()
                .unwrap()
                .angle_step,
            5.
        );
        release(&mut e);
        e.doc.validate_authoring().unwrap();
    }
    #[test]
    fn perspective_floor_grid_is_hidden_behind_existing_objects() {
        let mut e = editor();
        e.set_workspace_size((1280, 960));
        let pixel = e.project([0., 0.75, -1.], rect(&e)).unwrap();
        let mut original = vec![0; 1280 * 960 * 4];
        e.render(&mut original, (1280, 960), &textures());
        e.tool = Tool::Box;
        let mut drawing = vec![0; 1280 * 960 * 4];
        e.render(&mut drawing, (1280, 960), &textures());
        let index = (pixel.1 as usize * 1280 + pixel.0 as usize) * 4;
        assert_ne!(&original[index..index + 3], &[0, 0, 0]);
        assert_eq!(&original[index..index + 4], &drawing[index..index + 4]);
        assert!(drawing.chunks_exact(4).any(|p| p == [45, 65, 80, 255]));
    }

    #[test]
    fn perspective_tools_work_in_split_and_expanded_views_and_render_handles() {
        for (size, four, panel) in [
            ((800, 600), true, false),
            ((1365, 767), false, true),
            ((1365, 767), true, true),
        ] {
            for tool in [Tool::Box, Tool::Move, Tool::Resize, Tool::Rotate] {
                let mut e = editor();
                e.set_workspace_size(size);
                e.set_model_panel(panel);
                e.set_four_view_layout(four);
                toolbar(&mut e, tool);
                let before = e.doc.clone();
                if tool == Tool::Box {
                    start(&mut e, [-1., 0., 0.]);
                    e.pointer(e.project([1., 0., 2.], rect(&e)).unwrap());
                } else {
                    let p = start(&mut e, [-0.5, 0.5, -1.]);
                    let offset = if tool == Tool::Rotate { 90 } else { 16 };
                    e.pointer((p.0 + offset, p.1 - if tool == Tool::Rotate { 0 } else { 8 }));
                }
                assert!(
                    e.gesture
                        .as_ref()
                        .unwrap()
                        .perspective
                        .as_ref()
                        .unwrap()
                        .valid,
                    "{size:?} {four} {tool:?}: {}",
                    e.status
                );
                assert_ne!(e.doc, before, "{tool:?}");
                release(&mut e);
                let mut frame = vec![0; size.0 as usize * size.1 as usize * 4];
                e.render(&mut frame, size, &textures());
                assert_eq!(e.cache_doc.as_ref(), Some(&e.doc));
                assert!(frame.chunks_exact(4).all(|p| p[3] == 255));
                if !four {
                    if let Ok(directory) = std::env::var("BELLA_PERSPECTIVE_FRAMES") {
                        let path = std::path::Path::new(&directory).join(format!("{tool:?}.png"));
                        image::save_buffer(path, &frame, size.0, size.1, image::ColorType::Rgba8)
                            .unwrap();
                    }
                }
            }
        }
    }

    #[test]
    fn perspective_invalid_release_noop_cancel_and_layout_preserve_history() {
        let mut e = editor();
        e.selected.insert(1);
        e.execute("move 1 0 0", &textures()).unwrap();
        e.undo();
        let before = e.doc.clone();
        toolbar(&mut e, Tool::Move);
        let p = start(&mut e, [-0.5, 0.5, -1.]);
        release(&mut e);
        assert_eq!(e.doc, before);
        assert_eq!(e.redo.len(), 1);
        assert!(e.undo.is_empty());
        e.pointer(p);
        e.mouse(MouseButton::Left, true, false, &textures());
        e.pointer((p.0 - 25, p.1 - 15));
        assert_ne!(e.doc, before);
        e.save();
        assert!(e.status.contains("before saving"));
        e.pointer((-1, -1));
        release(&mut e);
        assert_eq!(e.doc, before);
        assert_eq!(e.redo.len(), 1);
        assert!(e.undo.is_empty());
        let p = start(&mut e, [-0.5, 0.5, -1.]);
        e.pointer((p.0 - 25, p.1 - 15));
        e.key(Key::Space, false, &textures());
        assert_eq!(e.doc, before);
        assert!(e.gesture.is_none());
        assert_eq!(e.maximized, Some(0));
        let mut e = editor();
        toolbar(&mut e, Tool::Box);
        e.camera.pitch = 0.;
        e.camera.yaw = 0.;
        let r = rect(&e);
        e.pointer((r.0 + r.2 / 2, r.1 + r.3 / 2 - 1));
        e.mouse(MouseButton::Left, true, false, &textures());
        assert!(e.gesture.is_none());
        assert!(e.status.contains("horizon"));
    }
}
