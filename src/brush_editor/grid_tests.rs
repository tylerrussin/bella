//! Cross-tool regression checks for one world origin and one active snap increment.
use super::*;
use workplane::Workplane;
fn grid() -> Grid {
    Grid {
        origin: [0.03125, -0.015625, 0.046875],
        spacing: 0.0625,
    }
}
fn near(a: V, b: V) {
    assert!(dot(sub(a, b), sub(a, b)) < 1e-12, "{a:?} != {b:?}");
}
fn textures() -> Vec<Texture> {
    vec![Texture {
        name: "grid".into(),
        image: crate::loader::texture::Texture::from_rgba8("grid", 1, 1, vec![180, 120, 60, 255])
            .unwrap(),
    }]
}
fn editor() -> BrushEditor {
    let mut doc = Document::empty();
    doc.grid = grid();
    let mut e = BrushEditor::new(doc, "/tmp/bella-grid-audit.bbrush".into(), false);
    e.set_model_panel(false);
    e.snap = 0.1875;
    e.depth = 0.75;
    e.center = e.doc.grid.origin;
    e
}
#[test]
fn brush_grid_flat_views_sketches_and_box_workplanes_share_world_origin() {
    let mut e = editor();
    e.set_four_view_layout(true);
    for view in 0..3 {
        let r = e.views().into_iter().find(|(v, _)| *v == view).unwrap().1;
        let (a, b, d) = BrushEditor::axes(view);
        let action = match d {
            1 => modeling::PanelAction::XZ,
            2 => modeling::PanelAction::XY,
            _ => modeling::PanelAction::ZY,
        };
        e.panel_action(action, &textures()).unwrap();
        near(e.model.plane.as_ref().unwrap().origin, e.doc.grid.origin);
        let pixel = (r.0 + r.2 / 2 + 2, r.1 + r.3 / 2 - 2);
        let mut expected = e.doc.grid.origin;
        expected[a] += e.snap;
        expected[b] += e.snap;
        near(e.world(pixel, view, r, true), expected);
        let mut plane = Workplane::world(d, e.doc.grid.origin[d]);
        plane.origin[a] += e.doc.grid.spacing;
        plane.origin[b] -= e.doc.grid.spacing;
        let raw = e.world(pixel, view, r, false);
        near(plane.snapped(&e.doc.grid, raw, e.snap).unwrap(), expected);
        e.model.sketch = Some(modeling::Sketch {
            plane: plane.clone(),
            kind: modeling::SketchKind::Rectangle,
            points: vec![],
            closed: false,
            hover: None,
            selected: None,
        });
        e.pointer(pixel);
        near(e.model.sketch.as_ref().unwrap().hover.unwrap(), expected);
        let spacing = e.doc.grid.display_increment(e.snap, 1.);
        for (start, end) in plane.grid_lines(&e.doc.grid, raw, spacing, 8) {
            for p in [start, end] {
                assert!(e.doc.grid.contains(p));
                for i in [a, b] {
                    let steps = (p[i] - e.doc.grid.origin[i]) / e.snap;
                    assert!((steps - steps.round()).abs() < 1e-8);
                }
            }
        }
        e.model.sketch = None;
    }
}
#[test]
fn brush_grid_fine_and_non_power_of_two_increments_keep_common_display_lines() {
    let g = grid();
    for snap in [0.0625, 0.1875, 0.25, 0.5, 1.] {
        for minimum in [0.25, 1., 3.] {
            let display = g.display_increment(snap, minimum);
            assert!(display >= minimum);
            assert!((display / snap - (display / snap).round()).abs() < 1e-8);
        }
        for axis in 0..3 {
            for coordinate in [-3.27, -0.2, 0.1, 2.74] {
                let snapped = g.snap_coordinate(coordinate, axis, snap);
                let mut p = g.origin;
                p[axis] = snapped;
                assert!(g.contains(p));
                assert!(
                    ((snapped - g.origin[axis]) / snap
                        - ((snapped - g.origin[axis]) / snap).round())
                    .abs()
                        < 1e-8
                );
                assert!(
                    (g.snap_delta(coordinate, snap) / snap - (coordinate / snap).round()).abs()
                        < 1e-8
                );
            }
        }
    }
    let mut slope = Workplane::world(1, g.origin[1]);
    slope.origin = g.origin;
    slope.n = unit([0., 1., -1.]);
    slope.u = [1., 0., 0.];
    slope.v = cross(slope.n, slope.u);
    let point = slope
        .snapped(&g, add(g.origin, [0.11, 0.12, 0.12]), 0.1875)
        .unwrap();
    near(point, add(g.origin, [0.1875; 3]));
}
#[test]
fn brush_grid_perspective_box_and_move_use_world_phase_on_offset_workplane() {
    let mut e = editor();
    e.set_workspace_size((1280, 960));
    e.camera.position = vec([-4., 3., -6.]);
    e.camera.yaw = -(4f32 / 6.).atan();
    e.camera.pitch = -(3f32 / 52f32.sqrt()).atan();
    let r = e.views()[0].1;
    let origin = e.doc.grid.origin;
    let mut plane = Workplane::world(1, origin[1]);
    plane.origin[0] += e.doc.grid.spacing;
    plane.origin[2] -= e.doc.grid.spacing;
    e.model.plane = Some(plane);
    e.key(Key::Key2, false, &textures());
    let start = add(origin, [-1.125, 0., 0.]);
    let end = add(origin, [1.125, 0., 1.875]);
    e.pointer(e.project(start, r).unwrap());
    e.mouse(MouseButton::Left, true, false, &textures());
    e.pointer(e.project(end, r).unwrap());
    e.mouse(MouseButton::Left, false, false, &textures());
    assert_eq!(e.doc.brushes.len(), 1, "{}", e.status);
    let (lo, hi) = e.doc.brushes[0].bounds().unwrap();
    near(lo, start);
    near(hi, add(origin, [1.125, 0.75, 1.875]));
    let check = |e: &BrushEditor| {
        e.doc.validate_authoring().unwrap();
        for c in e.doc.brushes[0].corners().unwrap() {
            for i in 0..3 {
                let q = (c.point[i] - origin[i]) / e.snap;
                assert!((q - q.round()).abs() < 1e-8, "{:?}", c.point);
            }
        }
    };
    check(&e);
    e.selected.clear();
    e.key(Key::Key4, false, &textures());
    let p = e.project(add(origin, [0., 0.375, 0.]), r).unwrap();
    e.pointer(p);
    e.mouse(MouseButton::Left, true, false, &textures());
    e.pointer((p.0 + 16, p.1 - 8));
    e.mouse(MouseButton::Left, false, false, &textures());
    check(&e);
    assert_ne!(e.doc.brushes[0].bounds().unwrap(), (lo, hi));
    assert_eq!(
        Document::decode(&e.doc.encode().unwrap(), &textures())
            .unwrap()
            .0,
        e.doc
    );
}

#[test]
fn brush_grid_explicit_prop_boxes_keep_arbitrary_plane_support() {
    let mut e = editor();
    e.set_workspace_size((1280, 960));
    e.model.prop = true;
    e.camera.position = vec([-4., 3., -6.]);
    e.camera.yaw = -(4f32 / 6.).atan();
    e.camera.pitch = -(3f32 / 52f32.sqrt()).atan();
    let mut plane = Workplane::world(1, 0.01);
    plane.n = unit([1., 1., 0.]);
    plane.u = [0., 0., 1.];
    plane.v = cross(plane.n, plane.u);
    let a = plane.point(-1., -1.);
    let b = plane.point(1., 1.);
    e.model.plane = Some(plane);
    e.key(Key::Key2, false, &textures());
    let r = e.views()[0].1;
    e.pointer(e.project(a, r).unwrap());
    e.mouse(MouseButton::Left, true, false, &textures());
    e.pointer(e.project(b, r).unwrap());
    e.mouse(MouseButton::Left, false, false, &textures());
    assert_eq!(e.doc.brushes.len(), 1, "{}", e.status);
    assert_eq!(e.doc.brushes[0].class, Classification::Prop);
    assert!(
        e.doc.brushes[0]
            .corners()
            .unwrap()
            .iter()
            .any(|c| !e.doc.grid.contains(c.point))
    );
    e.doc.validate_authoring().unwrap();
}
