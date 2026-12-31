use crate::{
    app::{App, CaptureMode, HostAction},
    builder::{Mode, move_player, walkable},
    editor::{Editor, Tool},
    level::{Cell, GRID, Level},
    math::vec3::Vec3,
    renderer::Extent,
    scene::Texture,
};
use std::{path::PathBuf, time::Duration};
use winit::event::{
    ElementState as State, MouseButton as Mouse, VirtualKeyCode as Key, WindowEvent,
};

fn textures() -> Vec<Texture> {
    [
        "normal/dark/dark_texture1_text.png",
        "normal/orange/orange_texture1_text.png",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, name)| Texture {
        name: name.into(),
        image: crate::loader::texture::Texture::from_rgba8(
            name,
            1,
            1,
            vec![80 + i as u8 * 100, 90, 100, 255],
        )
        .unwrap(),
    })
    .collect()
}
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "bella-builder-{}-{}",
            std::process::id(),
            ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn blank() -> Level {
    let mut l = Level {
        cells: [Cell::default(); GRID * GRID],
        spawn: (15, 15),
    };
    l.cells[255].floor = Some(0);
    l
}
fn editor() -> Editor {
    Editor::new(blank(), PathBuf::from("unused.bella"), true)
}
fn point(x: usize, z: usize) -> (i32, i32) {
    (16 + x as i32 * 28 + 14, 80 + z as i32 * 28 + 14)
}
fn aim(e: &mut Editor, x: usize, z: usize) {
    let (px, py) = point(x, z);
    e.pointer(px, py);
}
fn gesture(e: &mut Editor, a: (usize, usize), b: (usize, usize)) {
    aim(e, a.0, a.1);
    e.mouse(Mouse::Left, true, 2);
    aim(e, b.0, b.1);
    e.mouse(Mouse::Left, false, 2);
}
fn app(path: PathBuf) -> App {
    App::builder_with_textures(Extent::default(), path, textures()).unwrap()
}
fn press(a: &mut App, k: Key) -> HostAction {
    let action = a.handle_key(k, State::Pressed, false);
    a.handle_key(k, State::Released, false);
    action
}

#[test]
fn builder_serialization_preserves_stable_names_across_material_order() {
    let t = textures();
    let l = Level::starter(&t);
    let source = l.encode(&t).unwrap();
    assert!(source.starts_with("BELLA_LEVEL 1\nspawn 8 7\n"));
    assert_eq!(l, Level::decode(&source, &t).unwrap());
    let mut reversed = textures();
    reversed.reverse();
    let remapped = Level::decode(&source, &reversed).unwrap();
    assert_eq!(source, remapped.encode(&reversed).unwrap());
}
#[test]
fn builder_invalid_maps_have_useful_errors() {
    let t = textures();
    for (source, message) in [
        ("BELLA_LEVEL 2", "header"),
        ("BELLA_LEVEL 1\nspawn 16 0", "coordinates"),
        ("BELLA_LEVEL 1\nspawn 0 0", "floor without a wall"),
        ("BELLA_LEVEL 1\nfloor 0 0 absent.png", "missing texture"),
        ("BELLA_LEVEL 1\nspawn 0 0\nspawn 1 1", "malformed"),
        (
            "BELLA_LEVEL 1\nfloor 0 0 normal/dark/dark_texture1_text.png\nfloor 0 0 normal/dark/dark_texture1_text.png",
            "duplicate",
        ),
        ("BELLA_LEVEL 1", "missing a spawn"),
    ] {
        assert!(
            Level::decode(source, &t).unwrap_err().contains(message),
            "{message}"
        );
    }
}
#[test]
fn builder_safe_save_roundtrip_and_occupied_temp_preserves_file() {
    let dir = Temp::new();
    let path = dir.0.join("levels/room.bella");
    let t = textures();
    let level = Level::starter(&t);
    level.save(&path, &t).unwrap();
    assert_eq!(Level::load(&path, &t).unwrap(), level);
    let original = std::fs::read(&path).unwrap();
    let temp = path.with_extension("bella-saving");
    std::fs::write(&temp, "occupied").unwrap();
    let mut changed = level.clone();
    changed.cells[0].floor = Some(1);
    assert!(changed.save(&path, &t).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(std::fs::read_to_string(temp).unwrap(), "occupied");
}
#[test]
fn builder_reload_failure_preserves_document_history_and_dirty_state() {
    let dir = Temp::new();
    let path = dir.0.join("bad.bella");
    std::fs::write(&path, "invalid").unwrap();
    let mut e = Editor::new(blank(), path, true);
    let t = textures();
    gesture(&mut e, (1, 1), (4, 1));
    let changed = e.level.clone();
    e.key(Key::F9, false, &t);
    assert_eq!(e.level, changed);
    e.key(Key::F9, false, &t);
    assert_eq!(e.level, changed);
    assert!(e.status.contains("LOAD FAILED"));
    assert!(e.dirty());
    e.key(Key::Z, true, &t);
    assert_eq!(e.level, blank());
}
#[test]
fn builder_fast_strokes_are_contiguous_and_undo_as_one_action() {
    let mut e = editor();
    let t = textures();
    gesture(&mut e, (0, 0), (15, 0));
    assert!(e.level.cells[..16].iter().all(|c| c.floor == Some(0)));
    e.key(Key::Z, true, &t);
    assert_eq!(e.level, blank());
    e.key(Key::Y, true, &t);
    assert!(e.level.cells[..16].iter().all(|c| c.floor == Some(0)));
    gesture(&mut e, (0, 1), (15, 15));
    for z in 1..16 {
        assert!(
            e.level.cells[z * 16..z * 16 + 16]
                .iter()
                .any(|c| c.floor.is_some())
        );
    }
}
#[test]
fn builder_retraced_erase_stroke_only_removes_one_layer() {
    let mut e = editor();
    e.level.cells[0] = Cell {
        floor: Some(0),
        wall: Some(1),
    };
    aim(&mut e, 0, 0);
    e.mouse(Mouse::Right, true, 2);
    aim(&mut e, 1, 0);
    aim(&mut e, 0, 0);
    e.finish_stroke();
    assert_eq!(
        e.level.cells[0],
        Cell {
            floor: Some(0),
            wall: None
        }
    );
}
#[test]
fn builder_rectangles_preview_exact_commit_and_single_history_action() {
    for tool in [Tool::Floor, Tool::Wall] {
        let mut e = editor();
        e.rectangle = true;
        e.tool = tool;
        aim(&mut e, 5, 5);
        e.mouse(Mouse::Left, true, 2);
        aim(&mut e, 1, 2);
        let footprint = e.footprint();
        assert_eq!(e.level, blank());
        assert_eq!(footprint.len(), if tool == Tool::Floor { 20 } else { 14 });
        e.mouse(Mouse::Left, false, 2);
        for z in 0..15 {
            for x in 0..16 {
                assert_eq!(
                    e.level.cells[z * 16 + x] != Cell::default(),
                    footprint.contains(&(x, z))
                );
            }
        }
        e.key(Key::Z, true, &textures());
        assert_eq!(e.level, blank());
        e.key(Key::Y, true, &textures());
        assert!(e.dirty());
    }
}
#[test]
fn builder_rectangles_exclude_protected_spawn_and_keep_last_valid_endpoint() {
    let mut e = editor();
    e.rectangle = true;
    e.tool = Tool::Wall;
    aim(&mut e, 14, 14);
    e.mouse(Mouse::Left, true, 2);
    aim(&mut e, 15, 15);
    assert!(!e.footprint().contains(&(15, 15)));
    let footprint = e.footprint();
    e.pointer(-1, -1);
    assert_eq!(e.footprint(), footprint);
    e.finish_stroke();
    assert!(e.level.validate(2).is_ok());
}
#[test]
fn builder_spawn_requires_open_floor_and_is_undoable() {
    let mut e = editor();
    e.tool = Tool::Spawn;
    gesture(&mut e, (0, 0), (0, 0));
    assert_eq!(e.level.spawn, (15, 15));
    e.level.cells[0] = Cell {
        floor: Some(1),
        wall: Some(0),
    };
    gesture(&mut e, (0, 0), (0, 0));
    assert_eq!(e.level.spawn, (15, 15));
    e.level.cells[0].wall = None;
    gesture(&mut e, (0, 0), (0, 0));
    assert_eq!(e.level.spawn, (0, 0));
    e.key(Key::Z, true, &textures());
    assert_eq!(e.level.spawn, (15, 15));
}
#[test]
fn builder_save_reload_and_discard_confirmation() {
    let dir = Temp::new();
    let mut e = Editor::new(blank(), dir.0.join("room.bella"), false);
    let t = textures();
    assert!(!e.request_exit());
    gesture(&mut e, (1, 1), (3, 1));
    assert!(!e.request_exit());
    e.key(Key::F5, false, &t);
    assert!(!e.dirty());
    assert!(e.request_exit());
    let saved = e.level.clone();
    gesture(&mut e, (4, 1), (6, 1));
    e.key(Key::F9, false, &t);
    assert_ne!(e.level, saved);
    e.key(Key::F9, false, &t);
    assert_eq!(e.level, saved);
    assert!(!e.dirty());
}
#[test]
fn builder_geometry_culls_shared_faces_and_hidden_floors() {
    let mut l = blank();
    l.cells[255] = Cell::default();
    l.cells[0] = Cell {
        floor: Some(0),
        wall: Some(1),
    };
    let scene = l.build_scene(2);
    assert_eq!(scene.batches[0].tris.len(), 0);
    assert_eq!(scene.batches[1].tris.len(), 10);
    l.cells[1].wall = Some(0);
    let scene = l.build_scene(2);
    assert_eq!(
        scene.batches.iter().map(|m| m.tris.len()).sum::<usize>(),
        16
    );
    for mesh in &scene.batches {
        for t in &mesh.tris {
            let n = (t.p[1] - t.p[0]).cross(t.p[2] - t.p[0]);
            assert!(n.x.abs() + n.y.abs() + n.z.abs() > 0.0);
            assert!(t.p.iter().all(|p| p.w == 1.0 && p.y >= 0.0 && p.y <= 3.0));
        }
    }
}
#[test]
fn builder_collision_blocks_walls_void_and_long_movements() {
    let mut l = blank();
    for z in 0..4 {
        for x in 0..4 {
            l.cells[z * 16 + x].floor = Some(0);
        }
    }
    for z in 0..4 {
        l.cells[z * 16 + 2].wall = Some(1);
    }
    let p = Vec3::point(3.0, 1.7, 3.0);
    assert!(walkable(&l, p.x, p.z));
    let stopped = move_player(&l, p, 20.0, 0.0);
    assert!(stopped.x <= 4.0 - 0.22 + 0.001);
    let edge = move_player(&l, p, -20.0, 0.0);
    assert!(edge.x >= 0.22 - 0.001);
    let edge = move_player(&l, p, 0.0, 20.0);
    assert!(edge.z <= 8.0 - 0.22 + 0.001);
    let sliding = move_player(&l, p, 3.0, 2.0);
    assert!(sliding.x < 4.0);
    assert!(sliding.z > 4.9);
    assert_eq!(sliding.y, 1.7);
    assert!(!walkable(&l, f32::NAN, 1.0));
}
#[test]
fn builder_pointer_maps_actual_rounded_viewport_and_rejects_bars() {
    use crate::presentation::{Size, fit, frame_position};
    let extent = Extent::default();
    for size in [
        Size::new(800, 600),
        Size::new(1600, 1200),
        Size::new(1200, 600),
        Size::new(400, 900),
        Size::new(777, 555),
    ] {
        let v = fit(extent, size);
        let [left, top, w, h] = v;
        for (x, z) in [(0, 0), (15, 15), (7, 9)] {
            let (px, py) = point(x, z);
            let p = frame_position(
                extent,
                v,
                left as f64 + (px as f64 + 0.5) * w as f64 / 800.0,
                top as f64 + (py as f64 + 0.5) * h as f64 / 600.0,
            )
            .unwrap();
            assert_eq!(Editor::cell_at(p.0, p.1), Some((x, z)));
        }
        assert_eq!(
            frame_position(extent, v, (left + w) as f64, top as f64),
            None
        );
        assert_eq!(
            frame_position(extent, v, left as f64, (top + h) as f64),
            None
        );
        assert_eq!(
            frame_position(extent, v, left as f64 - 0.1, top as f64),
            None
        );
    }
}
#[test]
fn builder_toolbar_palette_and_outside_hit_testing() {
    let mut e = editor();
    e.pointer(16 + 85 + 10, 50);
    e.mouse(Mouse::Left, true, 2);
    assert!(e.tool == Tool::Wall);
    e.pointer(16 + 4 * 85 + 10, 50);
    e.mouse(Mouse::Left, true, 2);
    assert!(e.rectangle);
    e.pointer(488 + 58 + 10, 110);
    e.mouse(Mouse::Left, true, 2);
    assert_eq!(e.selected, 1);
    e.pointer(16 + 5 * 85 + 10, 50);
    assert_eq!(e.click_action(), Some(Key::F5));
    e.pointer(-1, -1);
    e.mouse(Mouse::Left, true, 2);
    assert_eq!(e.level, blank());
    assert_eq!(Editor::cell_at(464, 80), None);
    assert_eq!(Editor::cell_at(16, 528), None);
}
#[test]
fn builder_mode_switch_finishes_stroke_rebuilds_and_prevents_stale_input() {
    let dir = Temp::new();
    let mut a = app(dir.0.join("new.bella"));
    assert_eq!(
        a.handle_window_event(&WindowEvent::Focused(true)),
        HostAction::None
    );
    let (x, y) = point(1, 1);
    a.pointer(Some((x, y)));
    a.builder
        .as_mut()
        .unwrap()
        .editor
        .mouse(Mouse::Left, true, 2);
    a.handle_key(Key::W, State::Pressed, false);
    assert_eq!(press(&mut a, Key::Tab), HostAction::Capture);
    assert!(a.builder.as_ref().unwrap().mode == Mode::Preview);
    a.capture_result(Some(CaptureMode::Locked));
    let p = a.camera().position;
    a.update(Duration::from_millis(50));
    assert_eq!(a.camera().position.z, p.z);
    assert_eq!(press(&mut a, Key::Escape), HostAction::Release);
    assert!(a.builder.as_ref().unwrap().mode == Mode::Edit);
    let b = a.builder.as_mut().unwrap();
    b.editor.key(Key::Z, true, &b.textures);
    assert_eq!(b.editor.level.cells[17].floor, None);
    a.pointer(Some((x, y)));
    a.builder
        .as_mut()
        .unwrap()
        .editor
        .mouse(Mouse::Left, true, 2);
    assert_eq!(
        a.handle_window_event(&WindowEvent::Focused(false)),
        HostAction::Release
    );
    a.pointer(Some(point(2, 1)));
    assert_eq!(
        a.builder.as_ref().unwrap().editor.level.cells[18].floor,
        None
    );
}
#[test]
fn builder_preview_capture_failure_retry_and_close_warning_return_to_edit() {
    let dir = Temp::new();
    let mut a = app(dir.0.join("new.bella"));
    press(&mut a, Key::Tab);
    a.capture_result(None);
    assert_eq!(a.left_press(), HostAction::Capture);
    a.capture_result(Some(CaptureMode::Locked));
    assert_eq!(
        a.handle_window_event(&WindowEvent::CloseRequested),
        HostAction::Release
    );
    assert!(a.builder.as_ref().unwrap().mode == Mode::Edit);
    assert!(
        a.builder
            .as_ref()
            .unwrap()
            .editor
            .status
            .contains("UNSAVED")
    );
    assert_eq!(
        a.handle_window_event(&WindowEvent::CloseRequested),
        HostAction::Exit
    );
}
#[test]
fn builder_headless_room_corridor_preview_and_return_render() {
    let dir = Temp::new();
    let mut a = app(dir.0.join("new.bella"));
    {
        let b = a.builder.as_mut().unwrap();
        b.editor.tool = Tool::Floor;
        gesture(&mut b.editor, (8, 12), (8, 15));
        b.editor.tool = Tool::Erase;
        gesture(&mut b.editor, (8, 12), (8, 12));
    }
    let mut frame = vec![0; 800 * 600 * 4];
    a.render(&mut frame).unwrap();
    assert!(frame.chunks_exact(4).all(|p| p[3] == 255));
    if let Ok(path) = std::env::var("BELLA_TEST_EDITOR_FRAME") {
        image::save_buffer(path, &frame, 800, 600, image::ColorType::Rgba8).unwrap();
    }
    press(&mut a, Key::Tab);
    a.capture_result(Some(CaptureMode::Locked));
    a.render(&mut frame).unwrap();
    assert!(frame[800 * 24 * 4..].chunks_exact(4).any(|p| p[0] > 0));
    if let Ok(path) = std::env::var("BELLA_TEST_PREVIEW_FRAME") {
        image::save_buffer(path, &frame, 800, 600, image::ColorType::Rgba8).unwrap();
    }
    // Walk from the room through the opening into the new corridor.
    a.apply_replay_pose(crate::replay::Pose {
        position: Vec3::point(17.0, 1.7, 23.0),
        yaw: 0.0,
        pitch: 0.0,
    });
    a.handle_key(Key::W, State::Pressed, false);
    for _ in 0..24 {
        a.update(Duration::from_millis(50));
    }
    assert!(a.camera().position.z > 27.0);
    assert!(a.camera().position.z < 32.0);
    assert_eq!(press(&mut a, Key::Escape), HostAction::Release);
    a.render(&mut frame).unwrap();
}
#[test]
fn builder_scene_batches_share_color_and_depth() {
    let t = textures();
    let l = Level::starter(&t);
    let scene = l.build_scene(2);
    let extent = Extent::default();
    let mut frame = vec![0; extent.pixels() * 4];
    let mut depth = vec![f32::INFINITY; extent.pixels()];
    let camera = crate::camera::Camera::new(l.spawn_position());
    let projection =
        crate::math::mat4::Projection::new(90.0, extent.height_over_width(), 0.1, 1000.0).unwrap();
    let mut target = crate::renderer::RenderTarget::new(extent, &mut frame, &mut depth).unwrap();
    target.clear();
    scene.render(&t, &camera, &projection, &mut target).unwrap();
    assert!(frame.chunks_exact(4).any(|p| p[0] > 0 && p[0] < 100));
    assert!(frame.chunks_exact(4).any(|p| p[0] > 100));
    assert!(depth.iter().any(|d| d.is_finite()));
}

#[test]
fn builder_bundled_materials_startup_and_render() {
    let dir = Temp::new();
    let mut a = App::new_builder(Extent::default(), dir.0.join("new.bella")).unwrap();
    let b = a.builder.as_ref().unwrap();
    assert!(!b.textures.is_empty());
    assert!(b.textures.windows(2).all(|t| t[0].name < t[1].name));
    assert!(b.textures.iter().all(|t| {
        let (w, h) = t.image.dimensions();
        w <= 256 && h <= 256
    }));
    let mut frame = vec![0; 800 * 600 * 4];
    a.render(&mut frame).unwrap();
    if let Ok(path) = std::env::var("BELLA_TEST_EDITOR_FRAME") {
        image::save_buffer(path, &frame, 800, 600, image::ColorType::Rgba8).unwrap();
    }
    press(&mut a, Key::Tab);
    a.render(&mut frame).unwrap();
    if let Ok(path) = std::env::var("BELLA_TEST_PREVIEW_FRAME") {
        image::save_buffer(path, &frame, 800, 600, image::ColorType::Rgba8).unwrap();
    }
}

#[test]
fn builder_rectangle_after_right_erase_paints_instead_of_erasing() {
    let mut e = editor();
    aim(&mut e, 0, 0);
    e.mouse(Mouse::Right, true, 2);
    e.mouse(Mouse::Right, false, 2);
    e.rectangle = true;
    gesture(&mut e, (1, 1), (3, 3));
    assert_eq!(e.level.cells[2 * GRID + 2].floor, Some(0));
    e.key(Key::Z, true, &textures());
    assert_eq!(e.level, blank());
}
#[test]
fn builder_spawn_drag_can_revisit_an_earlier_cell() {
    let mut e = editor();
    for x in 0..4 {
        e.level.cells[x].floor = Some(0);
    }
    e.tool = Tool::Spawn;
    aim(&mut e, 0, 0);
    e.mouse(Mouse::Left, true, 2);
    aim(&mut e, 3, 0);
    aim(&mut e, 0, 0);
    e.finish_stroke();
    assert_eq!(e.level.spawn, (0, 0));
}
