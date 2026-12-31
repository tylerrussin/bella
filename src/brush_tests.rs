use crate::{
    app::{App, CaptureMode, HostAction},
    brush::*,
    brush_editor::{BrushEditor, Tool},
    brush_io,
    renderer::Extent,
    scene::Texture,
};
use winit::event::{
    ElementState as State, MouseButton as Button, VirtualKeyCode as Key, WindowEvent,
};
fn textures() -> Vec<Texture> {
    [
        ([170, 90, 50, 255], "brick.png"),
        ([90, 140, 170, 255], "steel.png"),
        ([130, 130, 70, 255], "stone.png"),
        ([90, 80, 70, 255], "ceiling.png"),
    ]
    .into_iter()
    .map(|(color, name)| Texture {
        name: name.into(),
        image: crate::loader::texture::Texture::from_rgba8(name, 1, 1, color.to_vec()).unwrap(),
    })
    .collect()
}
fn cube() -> Brush {
    Brush::cuboid(1, [-1.; 3], [1.; 3], "brick.png")
}
fn document() -> Document {
    let mut d = Document::empty();
    d.insert(cube());
    d
}
fn editor() -> BrushEditor {
    let mut e = BrushEditor::new(document(), "/tmp/bella-brush-tests.bbrush".into(), true);
    e.set_four_view_layout(true);
    e.set_model_panel(false);
    e
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 0.0001, "{a} != {b}")
}
struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        static ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "bella-brush-{}-{}",
            std::process::id(),
            ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
#[test]
fn brush_box_outward_winding_and_uv() {
    let b = cube();
    let polys = b.polygons().unwrap();
    assert_eq!(polys.len(), 6);
    for p in polys {
        let f = &b.faces[p.face];
        assert_eq!(p.points.len(), 4);
        let n = cross(sub(p.points[1], p.points[0]), sub(p.points[2], p.points[0]));
        assert!(dot(n, f.n) > 0.);
        for point in p.points {
            near(dot(f.n, point), f.d)
        }
    }
    let f = &b.faces[3];
    let uv = f.uv([2., 0., 4.]);
    near(uv.u as f64, 1.);
    near(uv.v as f64, 2.);
}
#[test]
fn brush_validation_rejects_degenerate_unbounded_and_nonfinite() {
    let mut b = cube();
    b.faces[0].d = -1.;
    assert!(b.polygons().is_err());
    let mut b = cube();
    b.faces.remove(0);
    assert!(b.polygons().is_err());
    let mut b = cube();
    b.faces[0].d = f64::NAN;
    assert!(b.polygons().is_err());
    let b = Brush::cuboid(1, [0.; 3], [5000.; 3], "brick.png");
    assert!(b.polygons().is_err());
    let b = Brush::cuboid(1, [0.; 3], [0.00001; 3], "brick.png");
    assert!(b.polygons().is_err());
}
#[test]
fn brush_clip_wedge_redundancy_and_retain_side() {
    let b = Brush::cuboid(1, [0.; 3], [2.; 3], "brick.png");
    let clipped = b
        .clip(Face::new(0, [0., 1., -1.], 0., "steel.png"))
        .unwrap();
    assert_eq!(clipped.faces.len(), 5);
    let polys = clipped.polygons().unwrap();
    assert_eq!(polys.len(), 5);
    assert!(
        polys
            .iter()
            .flat_map(|p| &p.points)
            .all(|p| p[1] <= p[2] + EPS)
    );
    let opposite = b
        .clip(Face::new(0, [0., -1., 1.], 0., "steel.png"))
        .unwrap();
    assert!(
        opposite
            .polygons()
            .unwrap()
            .iter()
            .flat_map(|p| &p.points)
            .all(|p| p[1] + EPS >= p[2])
    );
    assert_eq!(
        b.clip(Face::new(0, [1., 0., 0.], 5., "steel.png")).unwrap(),
        b
    );
    assert!(
        b.clip(Face::new(0, [1., 0., 0.], -1., "steel.png"))
            .is_err()
    );
}
#[test]
fn brush_oblique_clips_and_repeated_clips_valid() {
    let mut b = cube();
    for (n, d) in [
        ([1., 1., 0.], 1.5),
        ([-1., 0., 1.], 1.4),
        ([0., -1., -1.], 1.3),
    ] {
        b = b.clip(Face::new(0, n, d, "steel.png")).unwrap();
        b.polygons().unwrap();
    }
    let encoded = {
        let mut d = Document::empty();
        b.class = Classification::Prop; // synthetic oblique prop tests exempt roundtrip
        d.insert(b);
        d.encode().unwrap()
    };
    Document::decode(&encoded, &textures()).unwrap();
}
#[test]
fn brush_transform_preserves_ids_uv_settings_and_rotated_bounds() {
    let mut b = cube();
    b.faces[0].mapping.offset = [0.25, 0.5];
    let face = b.faces[0].clone();
    b.transform([4., 2., 1.], [2., 1., 1.], 1, 90., [0.; 3])
        .unwrap();
    let (lo, hi) = b.bounds().unwrap();
    near(lo[0], 3.);
    near(hi[2], 3.);
    assert_eq!(b.faces[0].id, face.id);
    assert_eq!(b.faces[0].mapping.scale, face.mapping.scale);
    assert_eq!(b.faces[0].mapping.rotation, face.mapping.rotation);
    // Translation changes the stored offset so the texture follows the object.
    let mut without_translation = cube();
    without_translation.faces[0] = face.clone();
    without_translation
        .transform([0.; 3], [2., 1., 1.], 1, 90., [0.; 3])
        .unwrap();
    let sample = [0.25, 0.5, 0.75];
    let original = without_translation.faces[0].uv(sample);
    let moved = b.faces[0].uv(add(sample, [4., 2., 1.]));
    near(original.u as f64, moved.u as f64);
    near(original.v as f64, moved.v as f64);
    let mut e = editor();
    e.selected.insert(1);
    e.execute("move 2 3 4", &textures()).unwrap();
    assert!(e.dirty());
    e.key(Key::Z, true, &textures());
    assert_eq!(e.doc, document());
    assert!(!e.dirty());
    e.key(Key::Y, true, &textures());
    near(e.doc.brushes[0].bounds().unwrap().0[0], 1.);
}
#[test]
fn brush_document_identity_and_mapping_limits() {
    let mut d = document();
    d.brushes.push(cube());
    assert!(d.validate().is_err());
    let mut d = document();
    d.brushes[0].faces[0].mapping.scale[0] = 0.;
    assert!(d.validate().is_err());
    let mut d = document();
    d.brushes[0].faces[1].id = 1;
    assert!(d.validate().is_err());
}
#[test]
fn brush_roundtrip_deterministic_and_material_names() {
    let mut d = document();
    d.brushes[0].faces[0].mapping = Mapping {
        offset: [0.25, -0.5],
        scale: [2., 0.5],
        rotation: 45.,
    };
    d.brushes[0].faces[0].material = "steel.png".into();
    let encoded = d.encode().unwrap();
    let mut t = textures();
    t.reverse();
    let (loaded, legacy) = Document::decode(&encoded, &t).unwrap();
    assert!(!legacy);
    assert_eq!(d, loaded);
    assert_eq!(encoded, loaded.encode().unwrap());
    let scene = d.scene(&t);
    assert_eq!(
        scene.batches.iter().map(|m| m.tris.len()).sum::<usize>(),
        12
    );
    assert_eq!(scene.batches[2].tris.len(), 2);
}
#[test]
fn brush_legacy_conversion_keeps_spawn_and_named_materials() {
    let t = textures();
    let legacy = crate::level::Level::starter(&t);
    let text = legacy.encode(&t).unwrap();
    let (d, converted) = Document::decode(&text, &t).unwrap();
    assert!(converted);
    d.validate().unwrap();
    let p = legacy.spawn_position();
    assert_eq!(d.spawn, [p.x as f64, p.y as f64, p.z as f64]);
    assert!(d.brushes.len() > 100);
    assert_eq!(legacy.encode(&t).unwrap(), text);
}
#[test]
fn brush_safe_save_and_failure_preserve_previous_file() {
    let temp = Temp::new();
    let p = temp.0.join("map.bbrush");
    let d = document();
    d.save(&p).unwrap();
    assert_eq!(Document::load(&p, &textures()).unwrap().0, d);
    std::fs::write(p.with_extension("brush-saving"), "occupied").unwrap();
    assert!(Document::empty().save(&p).is_err());
    assert_eq!(Document::load(&p, &textures()).unwrap().0, d);
    let mut invalid = d.clone();
    invalid.spawn[0] = f64::NAN;
    assert!(invalid.save(&p).is_err());
    assert_eq!(Document::load(&p, &textures()).unwrap().0, d);
}
#[test]
fn brush_failed_open_preserves_document_history_and_dirty() {
    let mut e = editor();
    e.selected.insert(1);
    e.execute("move 1 0 0", &textures()).unwrap();
    let before = e.doc.clone();
    e.execute("open never-exists-in-brush-tests.bbrush", &textures())
        .unwrap_err();
    e.execute("open never-exists-in-brush-tests.bbrush", &textures())
        .unwrap_err();
    assert_eq!(e.doc, before);
    e.key(Key::Z, true, &textures());
    assert_eq!(e.doc, document());
}
#[test]
fn brush_bounded_load_and_malformed_documents() {
    let temp = Temp::new();
    let path = temp.0.join("large");
    let f = std::fs::File::create(&path).unwrap();
    f.set_len(brush_io::MAX_BYTES + 1).unwrap();
    assert!(Document::load(&path, &textures()).is_err());
    for source in [
        "BELLA_BRUSH 2\n",
        "BELLA_BRUSH 1\nspawn 0 1 0\n",
        "BELLA_BRUSH 1\nnext 1\nspawn NaN 1 0\n",
        "BELLA_BRUSH 1\nnext 1\nspawn 0 1 0\nend\n",
    ] {
        assert!(Document::decode(source, &textures()).is_err())
    }
}
fn drag(e: &mut BrushEditor, a: (i32, i32), b: (i32, i32)) {
    let t = textures();
    e.pointer(a);
    e.mouse(Button::Left, true, false, &t);
    e.pointer(b);
    e.mouse(Button::Left, false, false, &t);
}
#[test]
fn brush_create_from_empty_drag_one_history_and_cancel() {
    let t = textures();
    let mut e = BrushEditor::new(Document::empty(), "none".into(), false);
    e.set_four_view_layout(true);
    e.set_model_panel(false);
    e.tool = Tool::Box;
    e.current = 1;
    drag(&mut e, (140, 150), (240, 230));
    assert_eq!(e.doc.brushes.len(), 1);
    assert!(
        e.doc.brushes[0]
            .faces
            .iter()
            .all(|f| f.material == "steel.png")
    );
    let created = e.doc.clone();
    e.key(Key::Z, true, &t);
    assert!(e.doc.brushes.is_empty());
    e.key(Key::Y, true, &t);
    assert_eq!(e.doc, created);
    e.pointer((150, 150));
    e.mouse(Button::Left, true, false, &t);
    e.pointer((220, 200));
    assert_ne!(e.doc, created);
    assert!(e.cancel());
    assert_eq!(e.doc, created);
    e.key(Key::Z, true, &t);
    assert!(e.doc.brushes.is_empty());
}
#[test]
fn brush_move_resize_rotate_gestures_and_invalid_numeric_rollback() {
    let t = textures();
    let mut e = editor();
    e.selected.insert(1);
    e.tool = Tool::Move;
    drag(&mut e, (200, 182), (232, 182));
    near(e.doc.brushes[0].bounds().unwrap().0[0], 1.);
    e.tool = Tool::Resize;
    drag(&mut e, (200, 182), (232, 182));
    near(e.doc.brushes[0].bounds().unwrap().1[0], 4.);
    let before = e.doc.clone();
    assert!(e.execute("scale 0 1 1", &t).is_err());
    assert_eq!(e.doc, before);
    e.tool = Tool::Rotate;
    drag(&mut e, (200, 182), (290, 182));
    e.doc.validate().unwrap();
    e.key(Key::Z, true, &t);
    assert_eq!(e.doc, before);
}
#[test]
fn brush_clip_preview_cancellation_and_commit() {
    let t = textures();
    let mut e = editor();
    e.selected.insert(1);
    let before = e.doc.clone();
    e.execute("clip 1 0 0 0", &t).unwrap();
    near(e.doc.brushes[0].bounds().unwrap().1[0], 0.);
    assert!(e.cancel());
    assert_eq!(e.doc, before);
    e.execute("clip 1 0 0 0", &t).unwrap();
    e.key(Key::X, false, &t);
    near(e.doc.brushes[0].bounds().unwrap().0[0], 0.);
    e.key(Key::Return, false, &t);
    e.key(Key::Z, true, &t);
    assert_eq!(e.doc, before);
}
#[test]
fn brush_multi_face_material_mapping_undo() {
    let t = textures();
    let mut e = editor();
    e.selected.insert(1);
    e.face_mode = true;
    e.face = Some((1, 2));
    e.current = 1;
    e.modifiers(false, true);
    e.key(Key::A, false, &t);
    e.modifiers(false, false);
    assert_eq!(
        e.doc.brushes[0]
            .faces
            .iter()
            .filter(|f| f.material == "steel.png")
            .count(),
        1
    );
    e.execute("uv 0.25 0.5 2 0.5 45", &t).unwrap();
    let f = &e.doc.brushes[0].faces[1];
    near(f.mapping.rotation, 45.);
    assert_eq!(e.doc.brushes[0].faces[0].mapping, Mapping::default());
    e.execute("uvreset", &t).unwrap();
    assert_eq!(e.doc.brushes[0].faces[1].mapping, Mapping::default());
    e.key(Key::Z, true, &t);
    near(e.doc.brushes[0].faces[1].mapping.rotation, 45.);
}
#[test]
fn brush_picking_cycles_overlaps_and_adds_selection() {
    let mut e = editor();
    let mut other = cube();
    other
        .transform([0., 3., 0.], [1.; 3], 1, 0., [0.; 3])
        .unwrap();
    e.doc.insert(other);
    e.selected.extend([1, 2]);
    e.frame_selection();
    e.selected.clear();
    let r = e.views()[0].1;
    let p = (r.0 + r.2 / 2, r.1 + r.3 / 2);
    e.pointer(p);
    e.pick(false);
    assert_eq!(e.selected.len(), 1);
    assert!(e.selected.contains(&2));
    e.pick(true);
    assert_eq!(e.selected.len(), 2);
    e.pick(true);
    assert_eq!(e.selected.len(), 1);
    assert!(e.face.is_none());
    e.key(Key::X, false, &textures());
    assert!(e.selected.is_empty());
}
#[test]
fn brush_picking_respects_letterbox_frame_conversion() {
    let mut e = editor();
    e.selected.insert(1);
    e.frame_selection();
    let viewport =
        crate::presentation::fit(Extent::default(), winit::dpi::PhysicalSize::new(1600, 1000));
    assert!(crate::presentation::frame_position(Extent::default(), viewport, 0., 100.).is_none());
    for view in [0, 1, 2, 3] {
        let r = e.views()[view].1;
        let frame = (r.0 + r.2 / 2, r.1 + r.3 / 2);
        let physical = (
            viewport[0] as f64 + (frame.0 as f64 + 0.5) * viewport[2] as f64 / 800.,
            viewport[1] as f64 + (frame.1 as f64 + 0.5) * viewport[3] as f64 / 600.,
        );
        let p = crate::presentation::frame_position(
            Extent::default(),
            viewport,
            physical.0,
            physical.1,
        )
        .unwrap();
        assert_eq!(p, frame);
        let (v, r) = e.view_at(p).unwrap();
        assert_eq!(v, view);
        let (o, d) = e.ray(p, v, r);
        assert!(e.doc.brushes[0].ray(o, d).is_some(), "view {v}");
    }
}
#[test]
fn brush_stacked_collision_passage_and_gravity() {
    let mut d = Document::empty();
    d.insert(Brush::cuboid(
        0,
        [-10., -1., -10.],
        [10., 0., 10.],
        "brick.png",
    ));
    d.insert(Brush::cuboid(0, [-2., 3., -2.], [2., 3.5, 2.], "brick.png"));
    d.insert(Brush::cuboid(0, [4., 0., -5.], [4.5, 8., 5.], "brick.png"));
    assert!(d.clear_at([0., 1.7, 0.]));
    assert!(!d.clear_at([0., 3.6, 0.]));
    assert!(d.clear_at([0., 5.2, 0.]));
    let p = d.walk([0., 1.7, 0.], [8., -0.25, 0.]);
    assert!(p[0] < 3.8);
    assert!(p[1] >= 1.64);
    let mut upper = [0., 5.2, 0.];
    for _ in 0..30 {
        upper = d.walk(upper, [0., -0.08, 0.]);
    }
    assert!(upper[1] >= 5.14);
    assert!(upper[1] < 5.3);
}
#[test]
fn brush_demo_roundtrip_features_and_scene() {
    let mut d = brush_io::demonstration(&textures());
    d.validate().unwrap();
    assert!(d.brushes.len() > 30);
    assert!(d.brushes.iter().any(|b| b.faces.len() == 5));
    assert_eq!(d.violations(), vec![33]);
    assert!(d.encode().is_err());
    d.brushes.retain(|b| b.id != 33); // deliberate removal of legacy off-grid architecture
    let text = d.encode().unwrap();
    assert_eq!(Document::decode(&text, &textures()).unwrap().0, d);
    assert!(d.clear_at(d.spawn));
    assert!(d.clear_at([0., 1.7, 18.]));
    assert!(d.clear_at([0., 5.2, 18.]));
    let s = d.scene(&textures());
    assert!(s.batches.iter().all(|b| !b.tris.is_empty()));
}
#[test]
fn brush_app_focus_mode_change_cancel_and_preview_capture() {
    let temp = Temp::new();
    let mut app =
        App::brush_with_textures(Extent::default(), temp.0.join("new.bbrush"), textures()).unwrap();
    let before = app
        .builder
        .as_ref()
        .unwrap()
        .brush
        .as_ref()
        .unwrap()
        .doc
        .clone();
    {
        let e = app.builder.as_mut().unwrap().brush.as_mut().unwrap();
        e.set_four_view_layout(true);
        e.set_model_panel(false);
        e.tool = Tool::Box;
        e.pointer((150, 150));
        e.mouse(Button::Left, true, false, &textures());
        e.pointer((250, 230));
        assert_ne!(e.doc, before);
    }
    app.handle_window_event(&WindowEvent::Focused(false));
    assert_eq!(
        app.builder.as_ref().unwrap().brush.as_ref().unwrap().doc,
        before
    );
    {
        let e = app.builder.as_mut().unwrap().brush.as_mut().unwrap();
        e.set_four_view_layout(true);
        e.set_model_panel(false);
        e.tool = Tool::Box;
        e.pointer((150, 150));
        e.mouse(Button::Left, true, false, &textures());
        e.pointer((250, 230));
    }
    assert_eq!(
        app.handle_key(Key::Tab, State::Pressed, false),
        HostAction::Capture
    );
    assert_eq!(
        app.builder.as_ref().unwrap().brush.as_ref().unwrap().doc,
        before
    );
    app.capture_result(Some(CaptureMode::Locked));
    app.handle_key(Key::E, State::Pressed, false);
    let y = app.camera().position.y;
    app.update(std::time::Duration::from_millis(50));
    assert!(app.camera().position.y > y);
    assert_eq!(
        app.handle_key(Key::Escape, State::Pressed, false),
        HostAction::Release
    );
}
#[test]
fn brush_headless_workspace_preview_and_bundled_demo_export() {
    let t = crate::scene::load_textures(std::path::Path::new("assets/textures/prototype")).unwrap();
    let d = brush_io::demonstration(&t);
    d.validate().unwrap();
    let bundled = Document::load(
        std::path::Path::new("assets/levels/architecture.bbrush"),
        &t,
    )
    .unwrap()
    .0;
    assert_eq!(&bundled.brushes[..d.brushes.len()], d.brushes.as_slice());
    assert_eq!(bundled.brushes.len(), d.brushes.len() + 1);
    assert_eq!(
        bundled.brushes.last().unwrap().bounds().unwrap(),
        ([-0.5, 0.5, -0.5], [0.5, 2.5, 0.5])
    );
    assert_eq!(bundled.violations(), vec![33]);
    assert!(d.encode().is_err());
    let mut d = d;
    d.brushes.retain(|b| b.id != 33); // explicitly repair legacy demo for the V2 export below
    if let Ok(path) = std::env::var("BELLA_EXPORT_BRUSH_DEMO") {
        d.save(std::path::Path::new(&path)).unwrap();
    }
    let mut e = BrushEditor::new(d.clone(), "demo.bbrush".into(), false);
    let mut frame = vec![0; 800 * 600 * 4];
    e.render(&mut frame, (800, 600), &t);
    if let Ok(path) = std::env::var("BELLA_BRUSH_FRAME") {
        image::save_buffer(path, &frame, 800, 600, image::ColorType::Rgba8).unwrap();
    }
    assert!(frame.chunks_exact(4).filter(|p| p[0] > 60).count() > 5000);
    let temp = Temp::new();
    let path = temp.0.join("demo.bbrush");
    d.save(&path).unwrap();
    let mut app = App::brush_with_textures(Extent::default(), path, t).unwrap();
    assert_eq!(
        app.handle_key(Key::Tab, State::Pressed, false),
        HostAction::Capture
    );
    app.render(&mut frame).unwrap();
    if let Ok(path) = std::env::var("BELLA_BRUSH_PREVIEW") {
        image::save_buffer(path, &frame, 800, 600, image::ColorType::Rgba8).unwrap();
    }
    assert!(frame.chunks_exact(4).filter(|p| p[0] > 20).count() > 5000);
}
#[test]
fn brush_plane_clip_sweep_and_closed_solid_rejection() {
    for i in 0..120 {
        let t = i as f64 * 0.37;
        let n = [t.cos(), (t * 1.7).sin(), (t * 2.3).cos()];
        let b = cube().clip(Face::new(0, n, 0.2, "steel.png")).unwrap();
        b.polygons().unwrap();
    }
    let mut b = cube();
    b.faces.push(b.faces[0].clone());
    b.faces.last_mut().unwrap().id = 7;
    assert!(b.polygons().is_err());
}
#[test]
fn brush_drag_handles_pan_zoom_and_spawn_history() {
    let t = textures();
    let mut e = editor();
    e.selected.insert(1);
    e.frame_selection();
    let r = e.views()[0].1;
    let center = e.world((r.0 + r.2 / 2, r.1 + r.3 / 2), 0, r, false);
    let pixel = (r.0 + r.2 / 2 + 59, r.1 + r.3 / 2 - 59);
    e.tool = Tool::Select;
    e.pointer(pixel);
    e.mouse(Button::Left, true, false, &t);
    assert_eq!(e.tool, Tool::Resize);
    e.pointer((pixel.0 + 30, pixel.1 - 30));
    e.mouse(Button::Left, false, false, &t);
    let (lo, hi) = e.doc.brushes[0].bounds().unwrap();
    near(lo[0], -1.);
    assert!(hi[0] > 1.);
    e.key(Key::Z, true, &t);
    assert_eq!(e.doc, document());
    let before = e.doc.clone();
    e.pointer((200, 182));
    e.mouse(Button::Middle, true, false, &t);
    e.pointer((230, 202));
    e.mouse(Button::Middle, false, false, &t);
    assert_ne!(e.world((200, 182), 0, r, false), center);
    e.wheel(1.);
    assert_eq!(e.doc, before);
    assert!(!e.dirty());
    e.tool = Tool::Spawn;
    drag(&mut e, (180, 180), (300, 240));
    assert_ne!(e.doc.spawn, before.spawn);
    e.key(Key::Z, true, &t);
    assert_eq!(e.doc, before);
}
#[test]
fn brush_palette_filter_current_material_and_typed_commands() {
    let t = textures();
    let mut e = editor();
    e.key(Key::F2, false, &t);
    for ch in "search steel".chars() {
        e.character(ch)
    }
    e.key(Key::Return, false, &t);
    assert!(e.palette);
    e.pointer((10, 100));
    e.mouse(Button::Left, true, false, &t);
    assert_eq!(e.current, 1);
    assert!(e.cancel());
    e.execute("wedge 2 0 2 4 3 8", &t).unwrap();
    assert_eq!(e.doc.brushes.last().unwrap().faces.len(), 5);
    assert!(
        e.doc
            .brushes
            .last()
            .unwrap()
            .faces
            .iter()
            .all(|f| f.material == "steel.png")
    );
}
#[test]
fn brush_walk_no_tunnel_through_thin_vertical_walls_and_ceilings() {
    let mut d = Document::empty();
    d.insert(Brush::cuboid(
        0,
        [1., -10., -5.],
        [1.001, 10., 5.],
        "brick.png",
    ));
    d.insert(Brush::cuboid(
        0,
        [-5., 3., -5.],
        [5., 3.01, 5.],
        "brick.png",
    ));
    let p = d.walk([0., 1.7, 0.], [40., 0., 0.]);
    assert!(p[0] < 0.79);
    let p = d.walk([0., 1.7, 0.], [0., 8., 0.]);
    assert!(p[1] < 3.);
}
#[test]
fn brush_focus_suppresses_held_vertical_input_after_capture() {
    let temp = Temp::new();
    let mut app =
        App::brush_with_textures(Extent::default(), temp.0.join("new"), textures()).unwrap();
    app.handle_key(Key::Tab, State::Pressed, false);
    app.capture_result(Some(CaptureMode::Locked));
    app.handle_key(Key::E, State::Pressed, false);
    app.handle_window_event(&WindowEvent::Focused(false));
    app.handle_window_event(&WindowEvent::Focused(true));
    assert_eq!(app.left_press(), HostAction::Capture);
    app.capture_result(Some(CaptureMode::Locked));
    let before = app.camera().position.y;
    app.update(std::time::Duration::from_millis(50));
    near(app.camera().position.y as f64, before as f64);
    app.handle_key(Key::E, State::Released, false);
    app.handle_key(Key::E, State::Pressed, false);
    app.update(std::time::Duration::from_millis(50));
    assert!(app.camera().position.y > before);
}
#[test]
fn brush_failed_save_keeps_dirty_snapshot_history_and_destination_tree() {
    let temp = Temp::new();
    let mut e = editor();
    e.path = temp.0.join("map");
    e.save();
    assert!(!e.dirty());
    e.selected.insert(1);
    e.execute("move 1 0 0", &textures()).unwrap();
    let changed = e.doc.clone();
    std::fs::write(e.path.with_extension("brush-saving"), "occupied").unwrap();
    e.save();
    assert!(e.dirty());
    assert_eq!(e.doc, changed);
    assert_eq!(Document::load(&e.path, &textures()).unwrap().0, document());
    e.key(Key::Z, true, &textures());
    assert!(!e.dirty());
    let directory = temp.0.join("destination");
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(directory.join("keep"), "important").unwrap();
    assert!(document().save(&directory).is_err());
    assert_eq!(
        std::fs::read_to_string(directory.join("keep")).unwrap(),
        "important"
    );
    assert!(!directory.with_extension("brush-saving").exists());
}
#[test]
fn brush_legacy_open_never_claims_occupied_conversion_destination() {
    let temp = Temp::new();
    let path = temp.0.join("source.bella");
    let text = crate::level::Level::starter(&textures())
        .encode(&textures())
        .unwrap();
    std::fs::write(&path, &text).unwrap();
    std::fs::write(path.with_extension("bbrush"), "occupied").unwrap();
    let mut app = App::brush_with_textures(Extent::default(), path.clone(), textures()).unwrap();
    let e = app.builder.as_mut().unwrap().brush.as_mut().unwrap();
    assert_ne!(e.path, path.with_extension("bbrush"));
    assert!(e.dirty());
    e.save();
    assert!(!e.dirty());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    assert_eq!(
        std::fs::read_to_string(path.with_extension("bbrush")).unwrap(),
        "occupied"
    );
}
#[test]
fn brush_right_drag_and_outside_click_cannot_mutate_document() {
    let mut e = editor();
    e.tool = Tool::Box;
    let before = e.doc.clone();
    e.pointer((150, 150));
    e.mouse(Button::Right, true, false, &textures());
    e.pointer((250, 220));
    e.mouse(Button::Right, false, false, &textures());
    assert_eq!(e.doc, before);
    e.palette = true;
    e.pointer((-1, -1));
    e.mouse(Button::Left, true, false, &textures());
    assert!(e.command.is_none());
    assert_eq!(e.doc, before);
}
#[test]
fn brush_editor_architecture_authoring_save_reload_and_preview() {
    let t = textures();
    let mut e = BrushEditor::new(Document::empty(), "unused".into(), false);
    for command in [
        "box -8 -0.5 -8 8 0 8",
        "box -8 -0.5 12 8 0 28",
        "box -2 -0.5 8 2 0 12",
        "box -8.5 0 -8 -8 6 8",
        "box 8 0 -8 8.5 6 8",
        "box -8.5 0 12 -8 6 28",
        "box 8 0 12 8.5 6 28",
        "box -8 0 -8.5 8 6 -8",
        "box -8 0 28 8 6 28.5",
        "box -8 0 8 -2 6 8.5",
        "box 2 0 8 8 6 8.5",
        "box -2 3.5 8 2 6 8.5",
        "box -8 0 11.5 -2 6 12",
        "box 2 0 11.5 8 6 12",
        "box -2 3.5 11.5 2 6 12",
        "box -2.5 0 8 -2 4 12",
        "box 2 0 8 2.5 4 12",
        "box -8 6 -8 8 6.5 8",
        "box -8 6 12 8 6.5 28",
        "box -5 0 0 -4 5 1",
        "box -6 3 17 6 3.5 19",
        "wedge 3 0 0 6 3 6",
        "box -1 0 22 3 4 22.5",
        "rotate y 90",
    ] {
        e.execute(command, &t).unwrap();
    }
    e.current = 1;
    e.modifiers(false, true);
    e.key(Key::A, false, &t);
    e.modifiers(false, false);
    for i in 0..8 {
        e.execute(
            &format!(
                "box -6 0 {} -4 {} {}",
                12. + i as f64 * 0.625,
                (i + 1) as f64 * 0.375,
                12. + (i + 1) as f64 * 0.625
            ),
            &t,
        )
        .unwrap();
    }
    e.current = 2;
    e.modifiers(false, true);
    e.key(Key::A, false, &t);
    e.modifiers(false, false);
    e.face_mode = true;
    let id = *e.selected.iter().next().unwrap();
    e.face = Some((id, 4));
    e.execute("uv 0.25 0.5 0.5 1 30", &t).unwrap();
    e.execute("spawn 0 1.7 -5", &t).unwrap();
    assert!(e.doc.clear_at([0., 1.7, 18.]));
    assert!(e.doc.clear_at([0., 5.2, 18.]));
    let temp = Temp::new();
    e.path = temp.0.join("authored.bbrush");
    e.save();
    assert!(!e.dirty());
    let mut app = App::brush_with_textures(Extent::default(), e.path.clone(), t).unwrap();
    assert_eq!(
        app.builder.as_ref().unwrap().brush.as_ref().unwrap().doc,
        e.doc
    );
    assert_eq!(
        app.handle_key(Key::Tab, State::Pressed, false),
        HostAction::Capture
    );
    let mut frame = vec![0; 800 * 600 * 4];
    app.render(&mut frame).unwrap();
    assert!(
        frame
            .chunks_exact(4)
            .filter(|p| p[0] > 0 || p[1] > 0)
            .count()
            > 10000
    );
}
#[test]
fn brush_pending_clip_cannot_be_saved_by_toolbar_and_escape_restores_document() {
    let temp = Temp::new();
    let t = textures();
    let mut e = editor();
    e.path = temp.0.join("preview.bbrush");
    e.selected.insert(1);
    e.execute("clip 1 0 0 0", &t).unwrap();
    e.pointer((210, 10));
    e.mouse(Button::Left, true, false, &t);
    assert!(!e.path.exists());
    assert!(e.cancel());
    assert_eq!(e.doc, document());
    assert!(!e.dirty());
    e.execute("clip 1 0 0 0", &t).unwrap();
    e.key(Key::Return, false, &t);
    e.save();
    assert!(e.path.exists());
    e.key(Key::Z, true, &t);
    assert_eq!(e.doc, document());
    assert!(e.dirty());
}

#[test]
fn brush_vertex_hull_geometry_metadata_and_rejections() {
    let mut b = cube();
    for f in &mut b.faces {
        f.mapping.offset = [f.id as f64, 0.];
        f.material = format!("face{}.png", f.id);
    }
    assert_eq!(b.corners().unwrap().len(), 8);
    assert_eq!(b.move_corners(&[7], [0.; 3]).unwrap(), b);
    for delta in [[0.5, 0.25, 0.75], [-0.5, -0.25, -0.25]] {
        let edited = b.move_corners(&[7], delta).unwrap();
        edited.polygons().unwrap();
        assert!(edited.faces.len() > 6);
        assert_eq!(edited, b.move_corners(&[7], delta).unwrap());
        for f in &edited.faces {
            if let Some(original) = b.faces.iter().find(|original| original.id == f.id) {
                assert_eq!(f.material, original.material);
                assert_eq!(f.mapping, original.mapping);
            }
            assert!(
                b.faces.iter().any(
                    |original| original.mapping == f.mapping && original.material == f.material
                )
            );
        }
        for f in &b.faces[..1] {
            assert!(edited.faces.contains(f));
        }
        let mut d = Document::empty();
        d.insert(edited);
        d.validate().unwrap();
    }
    let group: Vec<_> = b
        .corners()
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, c)| c.point[0] > 0.)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        b.move_corners(&group, [0.5, 0., 0.]).unwrap().faces.len(),
        6
    );
    for delta in [[-2., -2., -2.], [f64::NAN, 0., 0.], [4096., 0., 0.]] {
        assert!(b.move_corners(&[7], delta).is_err(), "{delta:?}");
    }
    // Pulling a corner into the old hull is a valid connected inward bend.
    let dented = b.move_corners(&[7], [-1., -1., -1.]).unwrap();
    assert_eq!(dented.corners().unwrap().len(), 8);
    assert!(
        dented
            .corners()
            .unwrap()
            .iter()
            .any(|c| dot(c.point, c.point) < EPS * EPS)
    );
    for c in b.corners().unwrap().into_iter().take(7) {
        assert!(
            dented
                .corners()
                .unwrap()
                .iter()
                .any(|q| dot(sub(q.point, c.point), sub(q.point, c.point)) < EPS * EPS)
        );
    }
    let wedge = b
        .clip(Face::new(7, [0., 1., -1.], 0., "brick.png"))
        .unwrap();
    wedge
        .move_corners(&[0], [-0.5, 0., 0.])
        .unwrap()
        .polygons()
        .unwrap();
    let mut angled = b.clone();
    angled.transform([0.; 3], [1.; 3], 1, 33., [0.; 3]).unwrap();
    angled
        .move_corners(&[0], [-0.5, 0.2, 0.])
        .unwrap()
        .polygons()
        .unwrap();
}

#[test]
fn brush_vertex_plane_limit_and_rotated_hull_sweep() {
    let mut faces = vec![
        Face::new(1, [0., 1., 0.], 1., "brick.png"),
        Face::new(2, [0., -1., 0.], 1., "brick.png"),
    ];
    for i in 0..24 {
        let a = i as f64 * std::f64::consts::TAU / 24.;
        faces.push(Face::new(i + 3, [a.cos(), 0., a.sin()], 1., "brick.png"));
    }
    let prism = Brush {
        id: 1,
        faces,
        edge_points: vec![],
        topology: vec![],
        class: Classification::Architectural,
    };
    let source = prism.corners().unwrap();
    let selected: Vec<_> = source
        .iter()
        .enumerate()
        .filter(|(_, c)| c.point[1] > 0.)
        .enumerate()
        .filter(|(i, _)| i % 2 == 0)
        .map(|(_, (i, _))| i)
        .collect();
    assert!(
        prism
            .move_corners(&selected, [0., 0.5, 0.])
            .unwrap_err()
            .contains("32 planes")
    );
    for angle in (0..360).step_by(15) {
        let mut b = cube();
        b.transform([0.; 3], [1.; 3], 1, angle as f64, [0.; 3])
            .unwrap();
        let p = b.corners().unwrap()[0].point;
        let delta = add(mul(p, 0.2), [0., 0.1, 0.]);
        b.move_corners(&[0], delta).unwrap().polygons().unwrap();
    }
}

#[test]
fn brush_vertex_groups_wedge_angled_and_minimum_volume() {
    let mut angled = cube();
    angled.transform([0.; 3], [1.; 3], 1, 27., [0.; 3]).unwrap();
    let wedge = cube()
        .clip(Face::new(7, [0., 1., -1.], 0., "brick.png"))
        .unwrap();
    for b in [cube(), wedge, angled] {
        let selected: Vec<_> = b
            .corners()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(_, c)| c.point[1] > 0.)
            .map(|(i, _)| i)
            .collect();
        for delta in [[0., 0.25, 0.], [0., -0.25, 0.]] {
            let edited = b.move_corners(&selected, delta).unwrap();
            edited.polygons().unwrap();
            let actual = edited.corners().unwrap();
            let source = b.corners().unwrap();
            for &i in &selected {
                let p = add(source[i].point, delta);
                assert!(
                    actual
                        .iter()
                        .any(|c| dot(sub(c.point, p), sub(c.point, p)) < EPS * EPS)
                );
            }
        }
    }
    let small = Brush::cuboid(1, [0.; 3], [0.02, 1., 0.02], "brick.png");
    let selected: Vec<_> = small
        .corners()
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, c)| c.point[1] > 0.)
        .map(|(i, _)| i)
        .collect();
    assert!(
        small
            .move_corners(&selected, [0., -0.9, 0.])
            .unwrap_err()
            .contains("volume")
    );
}

#[test]
fn brush_translation_keeps_texture_attached_on_all_faces_and_connected_surfaces() {
    let mut shapes = vec![cube()];
    let mut angled = cube();
    angled.class = Classification::Prop;
    angled.transform([0.; 3], [1.; 3], 1, 27., [0.; 3]).unwrap();
    shapes.push(angled);
    let b = cube().splice_edge([0., 1., -1.]).unwrap();
    let i = b
        .corners()
        .unwrap()
        .iter()
        .position(|c| c.point == [0., 1., -1.])
        .unwrap();
    shapes.push(b.move_corners(&[i], [0., -0.5, 0.5]).unwrap());
    for mut source in shapes {
        for face in &mut source.faces {
            face.mapping = Mapping {
                offset: [0.125, -0.5],
                scale: [0.75, -1.25],
                rotation: 37.,
            };
        }
        for delta in [
            [0.25, 0., 0.],
            [0., 0.5, 0.],
            [0., 0., 0.75],
            [1.25, -0.75, 2.5],
            [-2., 1., -0.25],
        ] {
            let mut moved = source.clone();
            moved.transform(delta, [1.; 3], 1, 0., [0.; 3]).unwrap();
            for polygon in source.polygons().unwrap() {
                let old = &source.faces[polygon.face];
                let new = moved.faces.iter().find(|f| f.id == old.id).unwrap();
                assert_eq!(old.material, new.material);
                assert_eq!(old.mapping.scale, new.mapping.scale);
                assert_eq!(old.mapping.rotation, new.mapping.rotation);
                let center = mul(
                    polygon.points.iter().fold([0.; 3], |a, p| add(a, *p)),
                    1. / polygon.points.len() as f64,
                );
                for point in polygon.points.into_iter().chain([center]) {
                    let a = old.uv(point);
                    let b = new.uv(add(point, delta));
                    near(a.u as f64, b.u as f64);
                    near(a.v as f64, b.v as f64);
                }
            }
        }
    }
}

#[test]
fn brush_moved_checker_texture_renders_identically_with_camera_following() {
    let pixels = (0..16 * 16)
        .flat_map(|i| {
            if (i % 16 / 4 + i / 16 / 4) % 2 == 0 {
                [220, 45, 30, 255]
            } else {
                [25, 170, 220, 255]
            }
        })
        .collect();
    let textures = vec![Texture {
        name: "checker".into(),
        image: crate::loader::texture::Texture::from_rgba8("checker", 16, 16, pixels).unwrap(),
    }];
    let mut doc = Document::empty();
    doc.insert(Brush::cuboid(0, [-1.; 3], [1.; 3], "checker"));
    let mut camera = crate::camera::Camera::new(vec([0., 0., -5.]));
    let render = |doc: &Document, camera: &crate::camera::Camera| {
        let extent = crate::renderer::Extent::new(128, 128).unwrap();
        let mut frame = vec![0; extent.pixels() * 4];
        let mut depth = vec![f32::INFINITY; extent.pixels()];
        let mut target =
            crate::renderer::RenderTarget::new(extent, &mut frame, &mut depth).unwrap();
        target.clear();
        let projection = crate::math::mat4::Projection::new(90., 1., 0.1, 20000.).unwrap();
        doc.scene(&textures)
            .render(&textures, camera, &projection, &mut target)
            .unwrap();
        frame
    };
    let before = render(&doc, &camera);
    doc.brushes[0]
        .transform([1.5, 0., 0.], [1.; 3], 1, 0., [0.; 3])
        .unwrap();
    camera.position.x += 1.5;
    assert_eq!(before, render(&doc, &camera));
}
