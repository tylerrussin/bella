//! Middle-mouse navigation leaves sketch points, solids and document history untouched.
use super::*;
impl BrushEditor {
    pub(super) fn start_pan(&mut self, view: usize, r: Rect, textures: &[Texture]) {
        let camera = self.camera.position;
        let origin = [camera.x as f64, camera.y as f64, camera.z as f64];
        let anchor = if view == 3 {
            let (o, d) = self.ray(self.pointer, 3, r);
            self.model
                .sketch
                .as_ref()
                .and_then(|s| s.plane.hit(o, d).or_else(|| s.points.first().copied()))
                .or_else(|| self.model.plane.as_ref().and_then(|p| p.hit(o, d)))
                .or_else(|| {
                    self.doc
                        .brushes
                        .iter()
                        .filter_map(|b| b.ray(o, d).map(|(t, _)| t))
                        .min_by(f64::total_cmp)
                        .map(|t| add(o, mul(d, t)))
                })
                .or_else(|| {
                    self.selection_bounds()
                        .map(|(lo, hi)| mul(add(lo, hi), 0.5))
                })
                .unwrap_or(self.center)
        } else {
            self.world(self.pointer, view, r, false)
        };
        self.gesture = Some(Gesture {
            before: self.doc.clone(),
            start: anchor,
            view,
            start_pixel: self.pointer,
            last: anchor,
            button: MouseButton::Middle,
            pan: if view == 3 { origin } else { self.center },
            material: textures[self.current].name.clone(),
            handle: None,
            vertex: None,
            perspective: None,
        });
        self.status = "Pan: hold middle mouse and drag; release to continue drawing".into();
    }
    pub(super) fn pan_pointer(&mut self, p: (i32, i32)) {
        let Some(g) = self.gesture.as_ref() else {
            return;
        };
        let Some((_, r)) = self.views().into_iter().find(|(v, _)| *v == g.view) else {
            return;
        };
        if !r.contains(p.0, p.1) {
            return;
        }
        let dx = (p.0 - g.start_pixel.0) as f64;
        let dy = (p.1 - g.start_pixel.1) as f64;
        if g.view == 3 {
            let look = self.camera.look_direction();
            let forward = [look.x as f64, look.y as f64, look.z as f64];
            let right = unit(cross([0., 1., 0.], forward));
            let up = cross(forward, right);
            let distance = dot(sub(g.start, g.pan), forward);
            let depth = if distance > 0.1 {
                distance.min(LIMIT * 2.)
            } else {
                10.
            };
            let pixel = 2. * depth / r.3 as f64;
            self.camera.position = vec(add(
                g.pan,
                add(mul(right, -dx * pixel), mul(up, dy * pixel)),
            ));
        } else {
            let (a, b, _) = Self::axes(g.view);
            self.center = g.pan;
            self.center[a] -= dx / self.zoom[g.view];
            self.center[b] += dy / self.zoom[g.view];
        }
        self.model_pointer();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modeling::{PanelAction, SketchKind};
    fn textures() -> Vec<Texture> {
        vec![Texture {
            name: "pan".into(),
            image: crate::loader::texture::Texture::from_rgba8(
                "pan",
                1,
                1,
                vec![180, 120, 60, 255],
            )
            .unwrap(),
        }]
    }
    fn editor(view: usize, kind: SketchKind) -> BrushEditor {
        let mut e = BrushEditor::new(
            Document::empty(),
            "/tmp/bella-pan-unused.bbrush".into(),
            true,
        );
        e.set_model_panel(false);
        e.maximized = Some(view);
        e.center = [0.; 3];
        e.camera.position = vec([0., 4., -6.]);
        e.camera.pitch = -(4f32 / 6.).atan();
        let axis = if view == 3 {
            1
        } else {
            BrushEditor::axes(view).2
        };
        let plane = match axis {
            1 => PanelAction::XZ,
            2 => PanelAction::XY,
            _ => PanelAction::ZY,
        };
        e.panel_action(plane, &textures()).unwrap();
        e.panel_action(
            if kind == SketchKind::Rectangle {
                PanelAction::Rectangle
            } else {
                PanelAction::Polygon
            },
            &textures(),
        )
        .unwrap();
        e
    }
    fn pixel(e: &BrushEditor, p: V) -> (i32, i32) {
        let (view, r) = e.views()[0];
        if view == 3 {
            e.project(p, r).unwrap()
        } else {
            e.screen(p, view, r)
        }
    }
    fn click(e: &mut BrushEditor, p: V) {
        e.pointer(pixel(e, p));
        e.mouse(MouseButton::Left, true, false, &textures());
        e.mouse(MouseButton::Left, false, false, &textures());
    }
    fn pose(e: &BrushEditor) -> [f32; 5] {
        [
            e.camera.position.x,
            e.camera.position.y,
            e.camera.position.z,
            e.camera.yaw,
            e.camera.pitch,
        ]
    }
    #[test]
    fn sketch_middle_drag_pans_every_view_and_continues_rectangle_and_polygon() {
        for view in 0..4 {
            for kind in [SketchKind::Rectangle, SketchKind::Polygon] {
                let mut e = editor(view, kind);
                let plane = e.model.plane.clone().unwrap();
                click(&mut e, plane.point(-1., -1.));
                assert_eq!(
                    e.model.sketch.as_ref().unwrap().points.len(),
                    1,
                    "{}",
                    e.status
                );
                let points = e.model.sketch.as_ref().unwrap().points.clone();
                let fields = e.model.fields.clone();
                let doc = e.doc.clone();
                let center = e.center;
                let camera = pose(&e);
                let start = e.pointer;
                e.mouse(MouseButton::Middle, true, false, &textures());
                assert_eq!(e.gesture.as_ref().unwrap().button, MouseButton::Middle);
                let end = (start.0 + 48, start.1 + 24);
                e.pointer(end);
                let projected = pixel(&e, points[0]);
                assert!(
                    (projected.0 - end.0).abs() <= 1 && (projected.1 - end.1).abs() <= 1,
                    "{view} {kind:?}: {projected:?} != {end:?}"
                );
                if view == 3 {
                    assert_ne!(pose(&e), camera);
                    assert_eq!(e.center, center);
                } else {
                    assert_eq!(pose(&e), camera);
                    assert_ne!(e.center, center);
                }
                assert_eq!(pose(&e)[3..], camera[3..]);
                let moved_pose = pose(&e);
                let moved_center = e.center;
                e.pointer(end);
                assert_eq!(pose(&e), moved_pose);
                assert_eq!(e.center, moved_center);
                e.mouse(MouseButton::Left, true, false, &textures());
                e.mouse(MouseButton::Left, false, false, &textures());
                assert_eq!(e.model.sketch.as_ref().unwrap().points, points);
                assert_eq!(e.model.fields, fields);
                e.mouse(MouseButton::Middle, false, false, &textures());
                assert!(e.gesture.is_none());
                assert_eq!(e.doc, doc);
                assert!(e.undo.is_empty() && e.redo.is_empty());
                assert!(!e.dirty());
                click(&mut e, plane.point(1., 1.));
                if kind == SketchKind::Rectangle {
                    assert!(e.model.sketch.as_ref().unwrap().closed);
                } else {
                    assert_eq!(
                        e.model.sketch.as_ref().unwrap().points.len(),
                        2,
                        "{}",
                        e.status
                    );
                    click(&mut e, plane.point(1., -1.));
                    click(&mut e, points[0]);
                    assert!(e.model.sketch.as_ref().unwrap().closed, "{}", e.status);
                }
                assert!(e.model.sketch.as_ref().unwrap().points.contains(&points[0]));
                assert_eq!(e.doc, doc);
                assert!(e.undo.is_empty());
            }
        }
    }
    #[test]
    fn sketch_escape_stops_middle_pan_without_discarding_the_profile() {
        let mut e = editor(3, SketchKind::Polygon);
        let plane = e.model.plane.clone().unwrap();
        click(&mut e, plane.point(-1., -1.));
        let points = e.model.sketch.as_ref().unwrap().points.clone();
        let p = e.pointer;
        e.mouse(MouseButton::Middle, true, false, &textures());
        e.pointer((p.0 + 32, p.1 - 16));
        e.key(Key::Escape, false, &textures());
        assert!(e.gesture.is_none());
        assert_eq!(e.model.sketch.as_ref().unwrap().points, points);
        e.mouse(MouseButton::Middle, false, false, &textures());
        click(&mut e, plane.point(1., 1.));
        assert_eq!(e.model.sketch.as_ref().unwrap().points.len(), 2);
        assert!(e.undo.is_empty());
        assert!(!e.dirty());
    }
}
