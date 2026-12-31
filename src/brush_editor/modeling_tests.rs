//! Workflow tests use the same shared actions and numeric paths as the panel.
use super::*;
use crate::app::{App, CaptureMode, HostAction};
use modeling::{PanelAction as A, SketchKind};
use winit::event::{ElementState as State, WindowEvent};
fn position(v: crate::math::vec3::Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}
fn textures() -> Vec<Texture> {
    (0..2)
        .map(|i| Texture {
            name: format!("m{i}"),
            image: crate::loader::texture::Texture::from_rgba8(
                "model-test",
                1,
                1,
                vec![110 + i * 40, 130, 150, 255],
            )
            .unwrap(),
        })
        .collect()
}
fn editor() -> BrushEditor {
    BrushEditor::new(
        Document::empty(),
        "/tmp/bella-model-tests.bbrush".into(),
        false,
    )
}
fn action(e: &mut BrushEditor, a: A) {
    if a == A::Apply && e.model.draw_mode && e.model.sketch.as_ref().is_some_and(|s| !s.closed) {
        e.complete_sketch().unwrap();
    }
    e.panel_action(a, &textures()).unwrap();
}
fn fields(e: &mut BrushEditor, values: &[&str]) {
    e.model.fields = values.iter().map(|s| s.to_string()).collect();
}
fn rectangle(e: &mut BrushEditor, values: &[&str]) {
    action(e, A::Rectangle);
    fields(e, values);
    action(e, A::Apply);
}
fn apply_distance(e: &mut BrushEditor, h: &str) {
    fields(e, &[h]);
    action(e, A::Apply);
}
#[test]
fn brush_model_wall_canopy_roof_group_history_and_v2() {
    let t = textures();
    let mut e = editor();
    e.execute("box -4 -0.5 -4 4 0 4", &t).unwrap();
    let floor = e.doc.clone();
    action(&mut e, A::XZ);
    rectangle(&mut e, &["0", "0", "0.5", "4"]);
    assert_eq!(e.model.sketch.as_ref().unwrap().kind, SketchKind::Rectangle);
    action(&mut e, A::Extrude);
    assert_eq!(e.doc.brushes.len(), 2);
    assert_eq!(e.undo.len(), 1);
    let preview = e.doc.clone();
    e.preview_model(&t);
    assert_eq!(e.doc, preview);
    assert_eq!(e.doc.next_id, floor.next_id + 1);
    apply_distance(&mut e, "3");
    assert!(e.model.sketch.is_none());
    let wall = e.doc.clone();
    assert_eq!(
        wall.brushes[1].bounds().unwrap(),
        ([0., 0., -4.], [0.5, 3., 0.])
    );
    assert_eq!(e.undo.len(), 2);
    action(&mut e, A::Undo);
    assert_eq!(e.doc, floor);
    e.key(Key::Y, true, &t);
    assert_eq!(e.doc, wall);
    let id = e.doc.brushes[1].id;
    e.face = Some((id, 2));
    action(&mut e, A::FacePlane);
    rectangle(&mut e, &["0.5", "-1", "1", "0.125"]);
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "1");
    e.doc.validate_authoring().unwrap();
    // A pitched prism has continuous planar slopes between compatible corners.
    action(&mut e, A::XY);
    action(&mut e, A::Polygon);
    {
        let s = e.model.sketch.as_mut().unwrap();
        s.points = vec![[0., 3., 0.], [2., 4., 0.], [2., 3., 0.]];
        s.selected = Some(2);
    }
    fields(&mut e, &["2", "3", "0"]);
    action(&mut e, A::Apply);
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "-4");
    e.selected = e.doc.brushes.iter().skip(1).map(|b| b.id).collect();
    action(&mut e, A::Group);
    let compound = e.doc.clone();
    e.execute("move 1 0 0", &t).unwrap();
    e.duplicate().unwrap();
    assert_eq!(e.doc.groups.len(), 2);
    assert_eq!(e.doc.groups[0].members.len(), 3);
    e.doc.validate_authoring().unwrap();
    let encoded = e.doc.encode().unwrap();
    assert_eq!(Document::decode(&encoded, &t).unwrap().0, e.doc);
    e.undo();
    e.undo();
    assert_eq!(e.doc, compound);
}
#[test]
fn brush_model_cut_preview_is_atomic_repeated_and_cancel_restores_ids() {
    let t = textures();
    let mut e = editor();
    e.execute("box 0 0 0 4 3 0.5", &t).unwrap();
    e.execute("group wall", &t).unwrap();
    let before = e.doc.clone();
    action(&mut e, A::XY);
    rectangle(&mut e, &["1", "0", "1", "2.25"]);
    action(&mut e, A::Cut);
    fields(&mut e, &["1"]);
    e.preview_model(&t);
    let candidate = e.doc.clone();
    assert!(candidate.brushes.len() > 1);
    for _ in 0..3 {
        e.preview_model(&t);
        assert_eq!(e.doc, candidate);
    }
    assert_eq!(e.undo.len(), 2);
    fields(&mut e, &["0.01"]);
    assert!(e.apply_model(&t).is_err());
    assert_eq!(e.doc, before);
    assert_eq!(e.undo.len(), 2);
    e.cancel();
    assert_eq!(e.doc, before);
    assert!(e.model.sketch.is_none());
    rectangle(&mut e, &["1", "0", "1", "2.25"]);
    action(&mut e, A::Cut);
    apply_distance(&mut e, "1");
    let cut = e.doc.clone();
    assert_eq!(cut.groups[0].members.len(), cut.brushes.len());
    e.undo();
    assert_eq!(e.doc, before);
    e.redo();
    assert_eq!(e.doc, cut);
    // Viewport drag ruler cancels an invalid final target, even after valid preview.
    let id = e.doc.brushes[0].id;
    e.face = Some((id, 4));
    action(&mut e, A::PushPull);
    fields(&mut e, &["0.5"]);
    e.preview_model(&t);
    let (_, r) = e.views()[0];
    let ruler = e.ruler(r);
    e.pointer = (ruler.0 + 10, ruler.1 + 5);
    assert!(e.model_mouse(MouseButton::Left, true, &t));
    fields(&mut e, &["0.01"]);
    e.preview_model(&t);
    assert!(e.model.operation.as_ref().unwrap().error.is_some());
    assert!(e.model_mouse(MouseButton::Left, false, &t));
    assert_eq!(e.doc, cut);
}
#[test]
fn brush_model_buttons_letterbox_minimum_and_numeric_ownership() {
    let t = textures();
    let mut e = editor();
    e.execute("box 0 0 0 1 1 1", &t).unwrap();
    for size in [(800, 600), (1365, 767), (1600, 1200)] {
        e.set_workspace_size(size);
        let undo = e
            .panel_buttons()
            .into_iter()
            .find(|(_, a, _, _)| *a == A::Undo)
            .unwrap()
            .0;
        let mut frame = vec![0; (size.0 * size.1 * 4) as usize];
        e.render(&mut frame, size, &t);
        assert!(frame.chunks_exact(4).all(|p| p[3] == 255));
        let p = crate::presentation::frame_position(
            Extent::new(size.0, size.1).unwrap(),
            [0, 0, size.0 / 2, size.1 / 2],
            (undo.0 + 5) as f64 / 2.,
            (undo.1 + 5) as f64 / 2.,
        )
        .unwrap();
        e.pointer(p);
        e.mouse(MouseButton::Left, true, false, &t);
        assert!(e.doc.brushes.is_empty());
        e.key(Key::Y, true, &t);
        assert_eq!(e.doc.brushes.len(), 1);
    }
    action(&mut e, A::XZ);
    action(&mut e, A::Rectangle);
    e.model.field = Some(0);
    e.model.select_all = true;
    let camera = e.camera.position;
    e.modifiers(false, true);
    e.key(Key::A, false, &t);
    e.modifiers(false, false);
    assert_eq!(e.doc.brushes[0].faces[0].material, "m0");
    e.text('1', &t);
    e.text('.', &t);
    e.text('5', &t);
    assert_eq!(e.model.fields[0], "1.5");
    assert_eq!(position(e.camera.position), position(camera));
}
#[test]
fn brush_model_host_wasd_without_capture_pauses_for_typing_and_focus() {
    let path = std::env::temp_dir().join(format!("bella-model-host-{}.bbrush", std::process::id()));
    let mut d = Document::empty();
    d.insert(Brush::cuboid(0, [-1.; 3], [1.; 3], "m0"));
    d.save(&path).unwrap();
    let mut app = App::brush_with_textures(Extent::default(), path.clone(), textures()).unwrap();
    let camera = position(
        app.builder
            .as_ref()
            .unwrap()
            .brush
            .as_ref()
            .unwrap()
            .camera
            .position,
    );
    assert_eq!(
        app.handle_key(Key::Grave, State::Pressed, false),
        HostAction::None
    );
    assert!(app.capture_mode().is_none() && !app.capture_pending());
    app.handle_key(Key::W, State::Pressed, false);
    app.update(std::time::Duration::from_millis(50));
    let flown = position(
        app.builder
            .as_ref()
            .unwrap()
            .brush
            .as_ref()
            .unwrap()
            .camera
            .position,
    );
    assert_ne!(flown, camera);
    assert_eq!(app.builder.as_ref().unwrap().brush.as_ref().unwrap().doc, d);
    {
        let e = app.builder.as_mut().unwrap().brush.as_mut().unwrap();
        action(e, A::XZ);
        action(e, A::Rectangle);
        e.model.field = Some(0);
    }
    app.update(std::time::Duration::from_millis(50));
    assert_eq!(
        position(
            app.builder
                .as_ref()
                .unwrap()
                .brush
                .as_ref()
                .unwrap()
                .camera
                .position
        ),
        flown
    );
    app.handle_window_event(&WindowEvent::Focused(false));
    app.handle_window_event(&WindowEvent::Focused(true));
    app.handle_key(Key::Tab, State::Pressed, false);
    assert_eq!(
        app.builder.as_ref().unwrap().mode,
        crate::builder::Mode::Preview
    );
    assert!(app.capture_pending());
    app.capture_result(Some(CaptureMode::Locked));
    assert_eq!(
        app.handle_key(Key::Escape, State::Pressed, false),
        HostAction::Release
    );
    assert_eq!(
        position(
            app.builder
                .as_ref()
                .unwrap()
                .brush
                .as_ref()
                .unwrap()
                .camera
                .position
        ),
        flown
    );
    std::fs::remove_file(path).unwrap();
}
#[test]
fn brush_model_headless_export_and_measured_workload() {
    let t = textures();
    let mut e = editor();
    action(&mut e, A::XZ);
    rectangle(&mut e, &["-2", "-1", "4", "0.5"]);
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "3");
    let wall = *e.selected.first().unwrap();
    action(&mut e, A::XY);
    rectangle(&mut e, &["-0.5", "0", "1", "2.25"]);
    action(&mut e, A::Offset);
    fields(&mut e, &["0.5"]);
    action(&mut e, A::Apply);
    rectangle(&mut e, &["-0.5", "0", "1", "2.25"]);
    action(&mut e, A::Cut);
    apply_distance(&mut e, "1");
    e.selected = e.doc.brushes.iter().map(|b| b.id).collect();
    action(&mut e, A::Group);
    let count = e.doc.brushes.len();
    assert!(count > 1);
    assert!(e.doc.brushes.iter().any(|b| b.id == wall));
    e.doc.validate_authoring().unwrap();
    e.camera.position = vec([-4., 3., -6.]);
    e.camera.yaw = -(4f32 / 6.).atan();
    e.camera.pitch = -0.25;
    let mut frame = vec![0; 800 * 600 * 4];
    let start = std::time::Instant::now();
    e.render(&mut frame, (800, 600), &t);
    eprintln!(
        "model workload: {} brushes / {} faces; frame {:?}; encoded snapshot {} bytes",
        count,
        e.doc.brushes.iter().map(|b| b.faces.len()).sum::<usize>(),
        start.elapsed(),
        e.doc.encode().unwrap().len()
    );
    if let Ok(path) = std::env::var("BELLA_MODEL_FRAME") {
        image::save_buffer(path, &frame, 800, 600, image::ColorType::Rgba8).unwrap();
    }
    let cutter = Brush::cuboid(0, [-0.25, 1., 0.5], [0.25, 2., 1.5], "m0");
    let ids: Vec<_> = e.doc.brushes.iter().map(|b| b.id).collect();
    let start = std::time::Instant::now();
    for _ in 0..10 {
        e.doc.cut(&ids, &cutter, "m0").unwrap();
    }
    eprintln!("10 partition previews {:?}", start.elapsed());
}
#[test]
fn brush_model_interruption_restores_every_operation_and_history_budget() {
    let t = textures();
    for mode in 0..4 {
        for interruption in 0..5 {
            let mut e = editor();
            e.execute("box 0 0 0 4 3 0.5", &t).unwrap();
            let before = e.doc.clone();
            action(&mut e, A::XY);
            if mode < 3 {
                rectangle(&mut e, &["1", "0", "1", "2.25"]);
                if mode == 1 {
                    action(&mut e, A::Extrude);
                }
                if mode == 2 {
                    action(&mut e, A::Cut);
                }
            } else {
                e.face = Some((1, 4));
                e.start_model(modeling::Kind::Chamfer(1, 2, 4), &t).unwrap();
            }
            match interruption {
                0 => {
                    e.key(Key::Escape, false, &t);
                }
                1 => e.interrupt(),
                2 => e.set_workspace_size((1000, 700)),
                3 => e.set_four_view_layout(true),
                _ => {
                    e.undo();
                    e.redo();
                }
            }
            assert_eq!(e.doc, before, "mode {mode} interruption {interruption}");
            assert!(e.model.operation.is_none());
            assert!(e.model.sketch.is_none());
            assert_eq!(e.doc.next_id, before.next_id);
        }
    }
    let mut e = editor();
    e.execute("box 0 0 0 1 1 1", &t).unwrap();
    e.execute("group NamedMetadata", &t).unwrap();
    let cost = BrushEditor::document_cost(&e.doc);
    let mut no_groups = e.doc.clone();
    no_groups.groups.clear();
    assert!(cost > BrushEditor::document_cost(&no_groups));
    for i in 0..110 {
        e.execute(&format!("spawn {} 1.7 0", i), &t).unwrap();
    }
    assert_eq!(e.undo.len(), 100);
    e.undo();
    let redo = e.redo.len();
    e.face = Some((1, 4));
    action(&mut e, A::PushPull);
    apply_distance(&mut e, "0");
    assert_eq!(e.redo.len(), redo);
    e.redo();
    assert!(e.undo.len() <= 100);
}
#[test]
fn brush_model_stress_bounded_preview_and_history_cost() {
    let mut d = Document::empty();
    for i in 0..MAX_BRUSHES {
        let x = (i % 64) as f64 * 2.;
        let z = (i / 64) as f64 * 2.;
        d.insert(Brush::cuboid(0, [x, 0., z], [x + 1., 1., z + 1.], "m0"));
    }
    d.group("Stress", d.brushes.iter().map(|b| b.id).collect())
        .unwrap();
    let start = std::time::Instant::now();
    d.validate_authoring().unwrap();
    let validation = start.elapsed();
    let snapshot = BrushEditor::document_cost(&d);
    let cutter = Brush::cuboid(0, [-1.; 3], [200.; 3], "m0");
    let ids: Vec<_> = d.brushes.iter().map(|b| b.id).collect();
    assert!(
        d.cut(&ids, &cutter, "m0")
            .unwrap_err()
            .contains("bounded preview")
    );
    let mut next = d.clone();
    let start = std::time::Instant::now();
    next.brushes[0] = next.brushes[0].push_pull(4, 0.25).unwrap();
    next.accept_from(&d).unwrap();
    let candidate = start.elapsed();
    let mut e = BrushEditor::new(d, "unused".into(), false);
    let mut frame = vec![0; 800 * 600 * 4];
    let start = std::time::Instant::now();
    e.render(&mut frame, (800, 600), &textures());
    eprintln!(
        "stress: {} brushes / {} faces; validation {:?}; candidate {:?}; frame {:?}; history snapshot {} bytes",
        MAX_BRUSHES,
        MAX_BRUSHES * 6,
        validation,
        candidate,
        start.elapsed(),
        snapshot
    );
    assert!(snapshot < 64 * 1024 * 1024);
}
#[test]
fn brush_model_invalid_pending_dimensions_cannot_extrude_last_valid_profile() {
    let mut e = editor();
    action(&mut e, A::XZ);
    rectangle(&mut e, &["0", "0", "1", "2"]);
    let before = e.doc.clone();
    let points = e.model.sketch.as_ref().unwrap().points.clone();
    fields(&mut e, &["0", "0", "1.01", "2"]);
    assert!(e.panel_action(A::Extrude, &textures()).is_err());
    assert_eq!(e.doc, before);
    assert_eq!(e.model.sketch.as_ref().unwrap().points, points);
    assert!(e.model.operation.is_none());
    fields(&mut e, &["0", "0", "1.0625", "2"]);
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "3");
    e.doc.validate_authoring().unwrap();
}
#[test]
fn brush_model_preview_alone_requests_capture_and_returns_to_uncaptured_edit() {
    let mut app = App::brush_with_textures(
        Extent::default(),
        format!("/tmp/bella-preview-missing-{}.bbrush", std::process::id()).into(),
        textures(),
    )
    .unwrap();
    assert_eq!(
        app.handle_key(Key::Grave, State::Pressed, false),
        HostAction::None
    );
    assert!(!app.capture_pending());
    assert_eq!(
        app.handle_key(Key::Tab, State::Pressed, false),
        HostAction::Capture
    );
    assert!(app.capture_result(Some(CaptureMode::Locked)));
    assert_eq!(
        app.handle_key(Key::Escape, State::Pressed, false),
        HostAction::Release
    );
    assert!(app.capture_mode().is_none());
    app.handle_key(Key::W, State::Pressed, false);
    app.update(std::time::Duration::from_millis(50));
    assert!(app.capture_mode().is_none());
}
#[test]
fn brush_model_prop_reclassification_and_legacy_material_failures_are_visible() {
    let t = textures();
    let mut e = editor();
    e.execute("box 0 0 0 1 1 1", &t).unwrap();
    action(&mut e, A::Classify);
    e.execute("rotate y 30", &t).unwrap();
    let before = e.doc.clone();
    let history = e.undo.len();
    assert!(
        e.panel_action(A::Classify, &t)
            .unwrap_err()
            .contains("grid-compatible")
    );
    assert_eq!(e.doc, before);
    assert_eq!(e.undo.len(), history);
    e.doc.brushes[0].class = Classification::Architectural;
    let legacy = e.doc.clone();
    e.current = 1;
    e.modifiers(false, true);
    e.key(Key::A, false, &t);
    e.modifiers(false, false);
    assert!(e.status.contains("grid-compatible"));
    assert_eq!(e.doc, legacy);
    assert_eq!(e.undo.len(), history);
}
#[test]
fn brush_model_faceted_assembly_mixed_class_group_duplicate_and_save() {
    let t = textures();
    let mut e = editor();
    e.execute("box -0.5 0 -0.5 0.5 0.25 0.5", &t).unwrap();
    action(&mut e, A::XZ);
    action(&mut e, A::Offset);
    fields(&mut e, &["0.25"]);
    action(&mut e, A::Apply);
    action(&mut e, A::Polygon);
    let points = [
        [-0.125, -0.25],
        [0.125, -0.25],
        [0.25, -0.125],
        [0.25, 0.125],
        [0.125, 0.25],
        [-0.125, 0.25],
        [-0.25, 0.125],
        [-0.25, -0.125],
    ];
    {
        let s = e.model.sketch.as_mut().unwrap();
        s.points = points.iter().map(|p| s.plane.point(p[0], p[1])).collect();
        s.selected = Some(7);
    }
    fields(&mut e, &["-0.25", "-0.125", "0"]);
    action(&mut e, A::Apply);
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "3");
    assert_eq!(e.doc.brushes[1].faces.len(), 10);
    e.execute("box 0 3 0 0.25 3.25 1.25", &t).unwrap();
    e.execute("box -0.5 3.25 0.75 0.5 3.75 1.75", &t).unwrap();
    action(&mut e, A::Classify);
    e.execute("rotate y 30", &t).unwrap();
    e.selected = e.doc.brushes.iter().map(|b| b.id).collect();
    e.execute("group LampAssembly", &t).unwrap();
    e.execute("move 1 0 1", &t).unwrap();
    let original = e.doc.clone();
    e.duplicate().unwrap();
    assert_eq!(e.doc.groups.len(), 2);
    assert_eq!(
        e.doc
            .brushes
            .iter()
            .filter(|b| b.class == Classification::Prop)
            .count(),
        2
    );
    assert_eq!(e.doc.groups[1].members.len(), 4);
    e.doc.validate_authoring().unwrap();
    assert_eq!(
        Document::decode(&e.doc.encode().unwrap(), &t).unwrap().0,
        e.doc
    );
    e.undo();
    assert_eq!(e.doc, original);
}

fn click_world(e: &mut BrushEditor, p: V) {
    let (v, r) = e.views()[0];
    let pixel = if v == 3 {
        e.project(p, r).unwrap()
    } else {
        e.screen(p, v, r)
    };
    assert!(
        r.contains(pixel.0, pixel.1),
        "test point outside viewport: {pixel:?}"
    );
    e.pointer(pixel);
    e.mouse(MouseButton::Left, true, false, &textures());
    e.mouse(MouseButton::Left, false, false, &textures());
}
fn done_enabled(e: &BrushEditor) -> bool {
    e.panel_buttons()
        .iter()
        .find(|(_, a, _, _)| *a == A::Apply)
        .unwrap()
        .3
}
#[test]
fn draw_mode_closes_line_chain_on_every_world_plane_and_preserves_history() {
    for (plane, view) in [(A::XZ, 0), (A::XY, 1), (A::ZY, 2)] {
        let mut e = editor();
        e.maximized = Some(view);
        e.center = [0.; 3];
        action(&mut e, plane);
        action(&mut e, A::Draw);
        assert!(e.model.draw_mode);
        assert!(!done_enabled(&e));
        assert!(e.panel_action(A::Apply, &textures()).is_err());
        let p = e.model.plane.clone().unwrap();
        let local = [
            [-2., -2.],
            [2., -2.],
            [2., 0.],
            [0., 0.],
            [0., 2.],
            [-2., 2.],
        ];
        for uv in local {
            click_world(&mut e, p.point(uv[0], uv[1]));
            assert!(!done_enabled(&e));
        }
        let points = e.model.sketch.as_ref().unwrap().points.clone();
        e.key(Key::A, false, &textures());
        e.key(Key::Key2, false, &textures());
        assert!(e.model.draw_mode && e.model.sketch.as_ref().unwrap().points == points);
        e.key(Key::Return, false, &textures());
        assert!(!e.model.sketch.as_ref().unwrap().closed);
        click_world(&mut e, points[0]);
        assert!(e.model.sketch.as_ref().unwrap().closed);
        assert!(e.model.draw_mode && done_enabled(&e));
        assert_eq!(e.model.sketch.as_ref().unwrap().points.len(), 6);
        assert!(e.undo.is_empty() && e.doc.brushes.is_empty());
        e.panel_action(A::Apply, &textures()).unwrap();
        assert!(!e.model.draw_mode);
        action(&mut e, A::Extrude);
        assert!(
            e.model.operation.as_ref().unwrap().error.is_none(),
            "{}",
            e.status
        );
        apply_distance(&mut e, "1");
        assert_eq!(e.doc.groups.len(), 1);
        assert_eq!(e.doc.groups[0].members.len(), 4);
        e.doc.validate_authoring().unwrap();
        let after = e.doc.clone();
        assert_eq!(
            Document::decode(&after.encode().unwrap(), &textures())
                .unwrap()
                .0,
            after
        );
        assert_eq!(e.undo.len(), 1);
        e.undo();
        assert!(e.doc.brushes.is_empty());
        e.redo();
        assert_eq!(e.doc, after);
    }
}
#[test]
fn draw_rectangle_requires_two_distinct_corners_and_done_keeps_profile() {
    let mut e = editor();
    e.maximized = Some(0);
    e.center = [0.; 3];
    action(&mut e, A::XZ);
    action(&mut e, A::Rectangle);
    click_world(&mut e, [-1., 0., -1.]);
    click_world(&mut e, [-1., 0., -1.]);
    assert!(!done_enabled(&e));
    assert!(!e.model.sketch.as_ref().unwrap().closed);
    click_world(&mut e, [1., 0., 1.]);
    assert!(done_enabled(&e) && e.model.draw_mode);
    e.panel_action(A::Apply, &textures()).unwrap();
    assert!(!e.model.draw_mode && e.model.sketch.as_ref().unwrap().closed);
    assert_eq!(e.model.sketch.as_ref().unwrap().points.len(), 4);
    assert!(e.doc.brushes.is_empty() && e.undo.is_empty());
}
#[test]
fn draw_on_face_extends_beyond_source_and_snaps_without_pixel_radius_limit() {
    let mut e = editor();
    e.execute("box 0 0 0 1 1 1", &textures()).unwrap();
    e.face = Some((1, 4));
    action(&mut e, A::FacePlane);
    e.maximized = Some(0);
    e.center = [0.; 3];
    e.zoom[0] = 160.;
    action(&mut e, A::Draw);
    let plane = e.model.plane.clone().unwrap();
    let p = [-1.125, 1., 0.125];
    e.pointer(e.screen(p, 0, e.views()[0].1));
    let hover = e.model.sketch.as_ref().unwrap().hover.unwrap();
    assert!(plane.compatible(&e.doc.grid, hover));
    assert!(hover[0] < 0.);
    assert!(e.model.sketch.as_ref().unwrap().plane.region.is_some());
    e.mouse(MouseButton::Left, true, false, &textures());
    assert_eq!(e.model.sketch.as_ref().unwrap().points.len(), 1);
}
#[test]
fn draw_crossed_outline_cannot_close_and_backspace_recovers() {
    let mut e = editor();
    e.maximized = Some(1);
    e.center = [0.; 3];
    action(&mut e, A::XY);
    action(&mut e, A::Draw);
    for p in [
        [-2., -2., 0.],
        [2., 2., 0.],
        [-2., 2., 0.],
        [2., -2., 0.],
        [-2., -2., 0.],
    ] {
        click_world(&mut e, p);
    }
    assert!(!done_enabled(&e));
    assert!(!e.model.sketch.as_ref().unwrap().closed);
    assert!(e.model.error.is_some());
    e.key(Key::Back, false, &textures());
    click_world(&mut e, [-2., -2., 0.]);
    assert!(e.model.sketch.as_ref().unwrap().closed && done_enabled(&e));
    e.key(Key::Back, false, &textures());
    assert_eq!(e.model.sketch.as_ref().unwrap().points.len(), 3);
    assert!(!e.model.sketch.as_ref().unwrap().closed);
    assert!(!done_enabled(&e));
}
#[test]
fn draw_concave_cut_preserves_notch_and_commits_one_transaction() {
    let mut e = editor();
    e.execute("box -3 -3 0 3 3 1", &textures()).unwrap();
    let before = e.doc.clone();
    e.maximized = Some(1);
    e.center = [0.; 3];
    action(&mut e, A::XY);
    action(&mut e, A::Draw);
    for p in [
        [-2., -2., 0.],
        [2., -2., 0.],
        [2., 0., 0.],
        [0., 0., 0.],
        [0., 2., 0.],
        [-2., 2., 0.],
        [-2., -2., 0.],
    ] {
        click_world(&mut e, p);
    }
    e.panel_action(A::Apply, &textures()).unwrap();
    action(&mut e, A::Cut);
    apply_distance(&mut e, "1");
    assert!(e.model.operation.is_none(), "{}", e.status);
    let hit = |x, y| {
        e.doc
            .brushes
            .iter()
            .any(|b| b.ray([x, y, -1.], [0., 0., 1.]).is_some())
    };
    assert!(!hit(-1., -1.));
    assert!(!hit(-1., 1.));
    assert!(!hit(1., -1.));
    assert!(hit(1., 1.));
    assert_eq!(e.undo.len(), 2);
    e.doc.validate_authoring().unwrap();
    e.undo();
    assert_eq!(e.doc, before);
}

#[test]
fn modeling_ad_adjust_distance_while_wheel_zooms_without_committing() {
    let t = textures();
    for mode in [A::Extrude, A::Cut, A::PushPull, A::Chamfer] {
        for view in [0, 3] {
            let mut e = editor();
            e.execute("box -2 -2 0 2 2 2", &t).unwrap();
            e.maximized = Some(view);
            if mode == A::Extrude || mode == A::Cut {
                action(&mut e, A::XY);
                rectangle(&mut e, &["-1", "-1", "2", "2"]);
                action(&mut e, mode);
            } else if mode == A::PushPull {
                e.face = Some((1, 4));
                action(&mut e, mode);
            } else {
                e.start_model(modeling::Kind::Chamfer(1, 2, 4), &t).unwrap();
            }
            fields(&mut e, &["0.5"]);
            e.preview_model(&t);
            let baseline = e.doc.clone();
            let history = e.undo.len();
            let (_, r) = e.views()[0];
            e.pointer((r.0 + r.2 / 2, r.1 + r.3 / 2));
            let camera = position(e.camera.position);
            let zoom = e.zoom;
            e.wheel(1.);
            assert_eq!(e.model.fields[0], "0.5");
            assert_eq!(e.doc, baseline);
            if view == 3 {
                assert_ne!(position(e.camera.position), camera);
            } else {
                assert!(e.zoom[0] > zoom[0]);
            }
            // Operations initially focus the numeric field; A/D still adjust distance.
            e.key(Key::D, false, &t);
            assert_eq!(e.model.fields[0], "0.75");
            assert_ne!(e.doc, baseline);
            assert!(
                e.model.operation.as_ref().unwrap().error.is_none(),
                "{}",
                e.status
            );
            assert!(e.model.operation.is_some());
            e.key(Key::A, false, &t);
            assert_eq!(e.model.fields[0], "0.5");
            assert_eq!(e.doc, baseline);
            // Neither mouse button steps the distance. Right drag remains camera look.
            e.mouse(MouseButton::Left, true, false, &t);
            e.mouse(MouseButton::Left, false, false, &t);
            e.mouse(MouseButton::Right, true, false, &t);
            if view == 3 {
                assert_eq!(e.gesture.as_ref().unwrap().button, MouseButton::Right);
            }
            e.mouse(MouseButton::Right, false, false, &t);
            assert_eq!(e.model.fields[0], "0.5");
            assert_eq!(e.doc, baseline);
            assert!(e.gesture.is_none());
            assert_eq!(e.undo.len(), history);
            // Numeric fields and panel clicks must not change distance.
            let field = e.field_rect(0);
            e.pointer((field.0 + 5, field.1 + 5));
            e.mouse(MouseButton::Left, true, false, &t);
            e.mouse(MouseButton::Left, false, false, &t);
            assert_eq!(e.model.field, Some(0));
            assert_eq!(e.model.fields[0], "0.5");
            e.panel_action(A::Apply, &t).unwrap();
            assert!(e.model.operation.is_none());
            assert_eq!(e.undo.len(), history + 1);
        }
    }
}

#[test]
fn modeling_numeric_fields_reject_ad_without_replacing_selected_values() {
    let t = textures();
    for mode in [A::Rectangle, A::Polygon, A::Offset, A::Extrude] {
        let mut e = editor();
        action(&mut e, A::XZ);
        if mode == A::Extrude {
            rectangle(&mut e, &["0", "0", "1", "2"]);
        }
        action(&mut e, mode);
        for i in 0..e.model.fields.len() {
            e.model.field = Some(i);
            for select_all in [true, false] {
                e.model.select_all = select_all;
                let fields = e.model.fields.clone();
                for letter in ['a', 'd', 'A', 'D'] {
                    e.text(letter, &t);
                    assert_eq!(e.model.fields, fields);
                    assert_eq!(e.model.select_all, select_all);
                }
            }
        }
    }
    // Filenames and commands still accept these letters.
    let mut e = editor();
    e.command = Some(String::new());
    for letter in ['a', 'd', 'A', 'D'] {
        e.text(letter, &t);
    }
    assert_eq!(e.command.as_deref(), Some("adAD"));
}

#[test]
fn modeling_numeric_fields_only_accept_digits_decimal_points_and_signs() {
    let t = textures();
    let mut e = editor();
    action(&mut e, A::XZ);
    action(&mut e, A::Offset);
    e.model.field = Some(0);
    e.model.select_all = true;
    for c in
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ !@#$%^&*()_/=,;:[]{}\\\"'é١".chars()
    {
        e.text(c, &t);
        assert_eq!(e.model.fields[0], "0");
        assert!(e.model.select_all);
    }
    for value in ["-12.5", "+0.25", "42"] {
        e.model.select_all = true;
        for c in value.chars() {
            e.text(c, &t);
        }
        assert_eq!(e.model.fields[0], value);
    }
}

#[test]
fn draw_multiple_outlines_persist_select_edit_and_extrude_until_plane_changes() {
    let t = textures();
    let mut e = editor();
    e.maximized = Some(1);
    e.center = [0.; 3];
    action(&mut e, A::XY);
    action(&mut e, A::Draw);
    let first = [[-3., -1., 0.], [-1., -1., 0.], [-1., 1., 0.], [-3., 1., 0.]];
    let second = [[1., -1., 0.], [3., -1., 0.], [2., 1., 0.]];
    for points in [&first[..], &second[..]] {
        for p in points.iter().chain(points.first()) {
            click_world(&mut e, *p);
        }
        assert!(e.model.draw_mode);
        assert!(e.model.sketch.as_ref().unwrap().closed);
    }
    assert_eq!(e.model.profiles.len(), 2);
    e.panel_action(A::Apply, &t).unwrap();
    assert!(!e.model.draw_mode);
    assert_eq!(e.model.profiles[0].points, first);
    assert_eq!(e.model.profiles[1].points, second);
    let mut frame = vec![0; 800 * 600 * 4];
    e.render(&mut frame, (800, 600), &t);
    if let Ok(path) = std::env::var("BELLA_MULTI_DRAW_FRAME") {
        image::save_buffer(path, &frame, 800, 600, image::ColorType::Rgba8).unwrap();
    }
    // Ordinary interruption and changing views retain completed outlines.
    e.interrupt();
    assert!(e.model.sketch.is_none());
    assert_eq!(e.model.profiles.len(), 2);
    e.set_four_view_layout(false);
    e.maximized = Some(1);
    click_world(&mut e, first[1]);
    assert_eq!(e.model.profile_index, Some(0));
    assert_eq!(e.model.sketch.as_ref().unwrap().selected, Some(1));
    fields(&mut e, &["-0.5", "-1", "0"]);
    e.panel_action(A::Apply, &t).unwrap();
    assert_eq!(e.model.profiles[0].points[1], [-0.5, -1., 0.]);
    // Confirmed extrusion consumes its source; other outlines remain selectable.
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "1");
    assert_eq!(e.doc.brushes.len(), 1);
    assert_eq!(e.model.profiles.len(), 1);
    action(&mut e, A::XY);
    assert_eq!(e.model.profiles.len(), 1);
    click_world(&mut e, second[0]);
    assert_eq!(e.model.profile_index, Some(0));
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "2");
    assert_eq!(e.doc.brushes.len(), 2);
    assert!(e.model.profiles.is_empty());
    e.undo();
    e.redo();
    assert!(e.model.profiles.is_empty());
    action(&mut e, A::XZ);
    assert!(e.model.profiles.is_empty() && e.model.sketch.is_none());
    assert_eq!(e.doc.brushes.len(), 2);
}

#[test]
fn draw_multiple_rectangles_and_kind_switch_keep_completed_profiles() {
    let mut e = editor();
    e.maximized = Some(0);
    e.center = [0.; 3];
    action(&mut e, A::XZ);
    action(&mut e, A::Rectangle);
    for (a, b) in [
        ([-3., 0., -1.], [-1., 0., 1.]),
        ([1., 0., -1.], [3., 0., 1.]),
    ] {
        click_world(&mut e, a);
        click_world(&mut e, b);
    }
    assert_eq!(e.model.profiles.len(), 2);
    assert!(e.model.draw_mode && done_enabled(&e));
    action(&mut e, A::Polygon);
    assert_eq!(e.model.profiles.len(), 2);
    assert!(done_enabled(&e));
    e.panel_action(A::Apply, &textures()).unwrap();
    assert!(!e.model.draw_mode && e.model.profiles.len() == 2);
    action(&mut e, A::Polygon);
    click_world(&mut e, [0., 0., 2.]);
    assert!(!done_enabled(&e));
    e.key(Key::Escape, false, &textures());
    assert_eq!(e.model.profiles.len(), 2);
    click_world(&mut e, [-3., 0., -1.]);
    assert_eq!(e.model.profile_index, Some(0));
    assert_eq!(e.model.fields, ["-3", "1", "2", "-2"]);
}

#[test]
fn changing_face_plane_clears_outlines_but_reselecting_same_face_keeps_them() {
    let mut e = editor();
    e.execute("box -2 -2 -2 2 2 2", &textures()).unwrap();
    e.face = Some((1, 4));
    action(&mut e, A::FacePlane);
    rectangle(&mut e, &["0", "0", "1", "1"]);
    assert_eq!(e.model.profiles.len(), 1);
    action(&mut e, A::FacePlane);
    assert_eq!(e.model.profiles.len(), 1);
    e.face = Some((1, 2));
    action(&mut e, A::FacePlane);
    assert!(e.model.profiles.is_empty());
    rectangle(&mut e, &["0", "0", "1", "1"]);
    action(&mut e, A::XY);
    assert!(e.model.profiles.is_empty());
}

fn three_outlines(e: &mut BrushEditor) {
    e.maximized = Some(1);
    e.center = [0.; 3];
    action(e, A::XY);
    for values in [
        ["-3", "-1", "2", "2"],
        ["1", "-1", "2", "2"],
        ["-1", "2", "2", "1"],
    ] {
        rectangle(e, &values);
    }
    assert_eq!(e.model.profiles.len(), 3);
}
fn select_first_two_outlines(e: &mut BrushEditor) {
    let first = e.model.profiles[0].points[0];
    let second = e.model.profiles[1].points[0];
    click_world(e, first);
    e.modifiers(true, false);
    click_world(e, second);
    e.modifiers(false, false);
    assert_eq!(e.model.selected_profiles, BTreeSet::from([0, 1]));
}
#[test]
fn multiple_outline_selection_toggles_and_extrusion_consumes_only_confirmed_sources() {
    let t = textures();
    let mut e = editor();
    three_outlines(&mut e);
    let unselected = e.model.profiles[2].points.clone();
    select_first_two_outlines(&mut e);
    let first = e.model.profiles[0].points[0];
    e.modifiers(true, false);
    click_world(&mut e, first);
    assert_eq!(e.model.selected_profiles, BTreeSet::from([1]));
    click_world(&mut e, first);
    e.modifiers(false, false);
    assert_eq!(e.model.selected_profiles, BTreeSet::from([0, 1]));
    action(&mut e, A::Extrude);
    assert_eq!(e.model.operation.as_ref().unwrap().profiles.len(), 2);
    assert_eq!(e.model.profiles.len(), 3);
    let preview = e.doc.clone();
    e.preview_model(&t);
    assert_eq!(e.doc, preview);
    assert_eq!(e.doc.brushes.len(), 2);
    assert!(e.undo.is_empty());
    fields(&mut e, &["0.01"]);
    assert!(e.apply_model(&t).is_err());
    assert!(e.doc.brushes.is_empty());
    assert_eq!(e.model.profiles.len(), 3);
    e.key(Key::Escape, false, &t);
    assert_eq!(e.model.profiles.len(), 3);
    select_first_two_outlines(&mut e);
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "1");
    assert_eq!(e.doc.brushes.len(), 2);
    assert_eq!(e.undo.len(), 1);
    assert_eq!(e.model.profiles.len(), 1);
    assert_eq!(e.model.profiles[0].points, unselected);
    assert!(e.model.selected_profiles.is_empty());
    assert!(e.model.sketch.is_none() && e.model.profile_index.is_none());
    // A remaining outline still works after the consumed indices were removed.
    click_world(&mut e, unselected[0]);
    action(&mut e, A::Extrude);
    apply_distance(&mut e, "2");
    assert_eq!(e.doc.brushes.len(), 3);
    assert!(e.model.profiles.is_empty());
    e.undo();
    assert_eq!(e.doc.brushes.len(), 2);
}
#[test]
fn multi_outline_cut_uses_negative_default_and_keeps_source_sketches() {
    let mut e = editor();
    e.execute("box -4 -2 -1 4 4 0", &textures()).unwrap();
    three_outlines(&mut e);
    select_first_two_outlines(&mut e);
    e.selected = BTreeSet::from([1]);
    let before = e.doc.clone();
    action(&mut e, A::Cut);
    assert_eq!(e.model.fields[0], "-1");
    assert!(
        e.model.operation.as_ref().unwrap().error.is_none(),
        "{}",
        e.status
    );
    e.panel_action(A::Apply, &textures()).unwrap();
    let hit = |x, y| {
        e.doc
            .brushes
            .iter()
            .any(|b| b.ray([x, y, 1.], [0., 0., -1.]).is_some())
    };
    assert!(!hit(-2., 0.));
    assert!(!hit(2., 0.));
    assert!(hit(0., 0.));
    assert!(hit(0., 2.5));
    assert_eq!(e.model.profiles.len(), 3);
    assert_eq!(e.undo.len(), 2);
    e.undo();
    assert_eq!(e.doc, before);
}

#[test]
fn staircase_outline_cut_succeeds_where_the_same_profile_extrudes() {
    let t = textures();
    let mut e = editor();
    e.execute("box -1 -1 -1 3 2 0", &t).unwrap();
    e.execute("group stair_wall", &t).unwrap();
    let before = e.doc.clone();
    let history = e.undo.len();
    action(&mut e, A::XY);
    action(&mut e, A::Polygon);
    let points = vec![
        [0.0625, 0.1875, 0.],
        [2.0625, 0.1875, 0.],
        [2.0625, 0.4375, 0.],
        [1.5625, 0.4375, 0.],
        [1.5625, 0.6875, 0.],
        [1.0625, 0.6875, 0.],
        [1.0625, 0.9375, 0.],
        [0.5625, 0.9375, 0.],
        [0.5625, 1.1875, 0.],
        [0.0625, 1.1875, 0.],
    ];
    let sketch = e.model.sketch.as_mut().unwrap();
    sketch.selected = Some(points.len() - 1);
    sketch.points = points.clone();
    fields(&mut e, &["0.0625", "1.1875", "0"]);
    e.complete_sketch().unwrap();
    e.panel_action(A::Apply, &t).unwrap();
    action(&mut e, A::Extrude);
    assert!(
        e.model.operation.as_ref().unwrap().error.is_none(),
        "Extrude: {}",
        e.status
    );
    e.cancel_model();
    e.maximized = Some(1);
    e.center = [0.; 3];
    click_world(&mut e, points[0]);
    action(&mut e, A::Cut);
    assert!(
        e.model.operation.as_ref().unwrap().error.is_none(),
        "Cut: {}",
        e.status
    );
    let preview = e.doc.clone();
    e.preview_model(&t);
    assert_eq!(e.doc, preview);
    assert_eq!(e.undo.len(), history);
    let hit = |x, y| {
        e.doc
            .brushes
            .iter()
            .any(|b| b.ray([x, y, 1.], [0., 0., -1.]).is_some())
    };
    for row in 0..4 {
        let y = 0.1875 + (row as f64 + 0.5) * 0.25;
        assert!(
            !hit(0.3125, y),
            "stair interior remained solid in row {row}"
        );
        assert!(
            hit(0.0625 + (4 - row) as f64 * 0.5 + 0.125, y),
            "solid beyond the riser was removed"
        );
    }
    assert!(hit(0., 0.5) && hit(0.3125, 1.3125));
    e.panel_action(A::Apply, &t).unwrap();
    assert_eq!(e.doc, preview);
    assert_eq!(e.undo.len(), history + 1);
    assert_eq!(e.model.profiles.len(), 1);
    assert_eq!(
        e.doc.groups[0].members,
        e.doc.brushes.iter().map(|b| b.id).collect::<Vec<_>>()
    );
    e.doc.validate_authoring().unwrap();
    assert_eq!(
        Document::decode(&e.doc.encode().unwrap(), &t).unwrap().0,
        e.doc
    );
    e.undo();
    assert_eq!(e.doc, before);
    click_world(&mut e, points[0]);
    action(&mut e, A::Cut);
    fields(&mut e, &["-0.01"]);
    assert!(e.apply_model(&t).is_err());
    assert_eq!(e.doc, before);
    assert_eq!(e.undo.len(), history);
    assert_eq!(e.redo.len(), 1);
    e.cancel_model();
    e.redo();
    assert_eq!(e.doc, preview);
}

#[test]
fn staircase_cut_handles_different_step_counts_and_proportions() {
    let t = textures();
    for steps in 3..=14 {
        for (width, height) in [(0.5, 0.25), (0.75, 0.5), (0.25, 0.75)] {
            let mut e = editor();
            e.execute("box -2 -2 -1 12 12 0", &t).unwrap();
            action(&mut e, A::XY);
            action(&mut e, A::Polygon);
            let mut points = vec![
                [0.0625, 0.1875, 0.],
                [0.0625 + steps as f64 * width, 0.1875, 0.],
            ];
            for row in 0..steps {
                points.push([
                    0.0625 + (steps - row) as f64 * width,
                    0.1875 + (row + 1) as f64 * height,
                    0.,
                ]);
                points.push([
                    0.0625 + (steps - row - 1) as f64 * width,
                    0.1875 + (row + 1) as f64 * height,
                    0.,
                ]);
            }
            let last = *points.last().unwrap();
            let sketch = e.model.sketch.as_mut().unwrap();
            sketch.selected = Some(points.len() - 1);
            sketch.points = points;
            e.model.fields = vec![last[0].to_string(), last[1].to_string(), "0".into()];
            e.complete_sketch().unwrap();
            e.panel_action(A::Apply, &t).unwrap();
            action(&mut e, A::Cut);
            assert!(
                e.model.operation.as_ref().unwrap().error.is_none(),
                "{steps} steps {width}x{height}: {}",
                e.status
            );
        }
    }
}
