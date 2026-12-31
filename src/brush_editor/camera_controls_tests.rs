//! Host input coverage for editing with free mouse controls and always-available WASD.
use super::*;
use crate::app::{App, HostAction};
use std::time::Duration;
use winit::event::{
    DeviceId, ElementState as State, ModifiersState, MouseScrollDelta, TouchPhase, WindowEvent,
};
fn textures() -> Vec<Texture> {
    (0..2)
        .map(|i| Texture {
            name: format!("m{i}"),
            image: crate::loader::texture::Texture::from_rgba8(
                "camera-controls",
                1,
                1,
                vec![120 + i * 50, 130, 140, 255],
            )
            .unwrap(),
        })
        .collect()
}
fn app() -> App {
    let mut app = App::brush_with_textures(
        Extent::default(),
        format!("/tmp/bella-camera-controls-{}.bbrush", std::process::id()).into(),
        textures(),
    )
    .unwrap();
    let mut doc = Document::empty();
    doc.insert(Brush::cuboid(0, [-1.; 3], [1.; 3], "m0"));
    let e = app.builder.as_mut().unwrap().brush.as_mut().unwrap();
    *e = BrushEditor::new(doc, "/tmp/bella-camera-controls-unused.bbrush".into(), true);
    e.set_model_panel(false);
    e.camera = Camera::new(vec([0., 2., -5.]));
    app.handle_window_event(&WindowEvent::Focused(true));
    app.pointer(Some((400, 300)));
    app
}
fn editor(app: &App) -> &BrushEditor {
    app.builder.as_ref().unwrap().brush.as_ref().unwrap()
}
fn edit(app: &mut App) -> &mut BrushEditor {
    app.builder.as_mut().unwrap().brush.as_mut().unwrap()
}
fn position(app: &App) -> V {
    let p = editor(app).camera.position;
    [p.x as f64, p.y as f64, p.z as f64]
}
fn tick(app: &mut App) {
    app.update(Duration::from_millis(50));
}
fn key(app: &mut App, key: Key, pressed: bool) {
    assert_eq!(
        app.handle_key(
            key,
            if pressed {
                State::Pressed
            } else {
                State::Released
            },
            false
        ),
        HostAction::None
    );
}
fn wheel(app: &mut App, amount: f32) {
    app.handle_window_event(&WindowEvent::MouseWheel {
        device_id: unsafe { DeviceId::dummy() },
        delta: MouseScrollDelta::LineDelta(0., amount),
        phase: TouchPhase::Moved,
        modifiers: ModifiersState::empty(),
    });
}
fn modifiers(app: &mut App, keys: ModifiersState) {
    app.handle_window_event(&WindowEvent::ModifiersChanged(keys));
}
#[test]
fn edit_wasd_moves_without_capture_and_wheel_switches_between_speed_and_zoom() {
    let mut app = app();
    let before = editor(&app).doc.clone();
    let start = position(&app);
    assert!(
        !editor(&app)
            .panel_buttons()
            .iter()
            .any(|(_, _, name, _)| name.contains("NAVIGATE"))
    );
    key(&mut app, Key::Grave, true);
    assert!(!app.capture_pending());
    key(&mut app, Key::W, true);
    wheel(&mut app, 2.);
    assert_eq!(position(&app), start);
    assert!(editor(&app).camera_speed > 5.);
    let speed = editor(&app).camera_speed;
    tick(&mut app);
    assert!(position(&app)[2] > start[2] + 0.3);
    assert!(app.capture_mode().is_none());
    key(&mut app, Key::W, false);
    let moved = position(&app);
    wheel(&mut app, 1.);
    assert!((position(&app)[2] - moved[2] - 1.).abs() < 1e-5);
    assert_eq!(editor(&app).camera_speed, speed);
    key(&mut app, Key::W, true);
    key(&mut app, Key::A, true);
    key(&mut app, Key::W, false);
    let p = position(&app);
    wheel(&mut app, 1.);
    assert_eq!(position(&app), p);
    assert!(editor(&app).camera_speed > speed);
    wheel(&mut app, 1000.);
    assert_eq!(editor(&app).camera_speed, 128.);
    wheel(&mut app, -1000.);
    assert_eq!(editor(&app).camera_speed, 0.25);
    key(&mut app, Key::A, false);
    assert_eq!(editor(&app).doc, before);
    assert!(editor(&app).undo.is_empty());
    assert!(!editor(&app).dirty());
}
#[test]
fn edit_wasd_and_alt_material_splice_shortcuts_do_not_conflict() {
    let mut app = app();
    edit(&mut app).selected.insert(1);
    edit(&mut app).current = 1;
    let doc = editor(&app).doc.clone();
    let p = position(&app);
    key(&mut app, Key::A, true);
    tick(&mut app);
    assert!(position(&app)[0] < p[0]);
    assert_eq!(editor(&app).doc, doc);
    key(&mut app, Key::A, false);
    modifiers(&mut app, ModifiersState::ALT);
    let p = position(&app);
    key(&mut app, Key::A, true);
    tick(&mut app);
    assert_eq!(position(&app), p);
    assert!(
        editor(&app).doc.brushes[0]
            .faces
            .iter()
            .all(|f| f.material == "m1")
    );
    key(&mut app, Key::A, false);
    modifiers(&mut app, ModifiersState::empty());
    key(&mut app, Key::V, true);
    key(&mut app, Key::V, false);
    key(&mut app, Key::S, true);
    tick(&mut app);
    assert!(!editor(&app).vertex.splice);
    key(&mut app, Key::S, false);
    modifiers(&mut app, ModifiersState::ALT);
    let p = position(&app);
    key(&mut app, Key::S, true);
    tick(&mut app);
    assert!(editor(&app).vertex.splice);
    assert_eq!(position(&app), p);
    key(&mut app, Key::S, false);
    modifiers(&mut app, ModifiersState::empty());
}
#[test]
fn edit_controls_pause_for_text_focus_and_blur_without_stuck_movement() {
    let mut app = app();
    key(&mut app, Key::W, true);
    tick(&mut app);
    let p = position(&app);
    key(&mut app, Key::F2, true);
    tick(&mut app);
    assert_eq!(position(&app), p);
    key(&mut app, Key::W, false);
    key(&mut app, Key::W, true);
    app.handle_window_event(&WindowEvent::ReceivedCharacter('w'));
    tick(&mut app);
    assert_eq!(position(&app), p);
    assert_eq!(editor(&app).command.as_deref(), Some("w"));
    key(&mut app, Key::Escape, true);
    key(&mut app, Key::Escape, false);
    tick(&mut app);
    assert_eq!(position(&app), p);
    key(&mut app, Key::W, false);
    key(&mut app, Key::W, true);
    tick(&mut app);
    assert_ne!(position(&app), p);
    app.handle_window_event(&WindowEvent::Focused(false));
    let p = position(&app);
    tick(&mut app);
    assert_eq!(position(&app), p);
    app.handle_window_event(&WindowEvent::Focused(true));
    key(&mut app, Key::W, true);
    tick(&mut app);
    assert_eq!(position(&app), p);
    key(&mut app, Key::W, false);
    key(&mut app, Key::W, true);
    tick(&mut app);
    assert_ne!(position(&app), p);
}
#[test]
fn edit_camera_moves_while_looking_but_preserves_frozen_object_drags() {
    let mut app = app();
    let t = textures();
    edit(&mut app).mouse(MouseButton::Right, true, false, &t);
    key(&mut app, Key::W, true);
    let p = position(&app);
    tick(&mut app);
    assert_ne!(position(&app), p);
    edit(&mut app).mouse(MouseButton::Right, false, false, &t);
    key(&mut app, Key::W, false);
    {
        let e = edit(&mut app);
        e.tool = Tool::Move;
        e.selected.clear();
        let r = e.views()[0].1;
        let pixel = e.project([-0.5, 0.5, -1.], r).unwrap();
        e.pointer(pixel);
        e.mouse(MouseButton::Left, true, false, &t);
        assert!(e.gesture.is_some());
    }
    key(&mut app, Key::W, true);
    let p = position(&app);
    tick(&mut app);
    assert_eq!(position(&app), p);
    edit(&mut app).mouse(MouseButton::Left, false, false, &t);
    tick(&mut app);
    assert_eq!(position(&app), p);
    key(&mut app, Key::W, false);
    key(&mut app, Key::W, true);
    tick(&mut app);
    assert_ne!(position(&app), p);
}
#[test]
fn edit_movement_preserves_overhead_pitch_and_ctrl_shortcuts() {
    let mut app = app();
    edit(&mut app).camera.pitch = -std::f32::consts::FRAC_PI_2;
    let pitch = editor(&app).camera.pitch;
    let p = position(&app);
    key(&mut app, Key::W, true);
    tick(&mut app);
    assert_eq!(editor(&app).camera.pitch, pitch);
    assert!(position(&app)[1] < p[1]);
    key(&mut app, Key::W, false);
    modifiers(&mut app, ModifiersState::CTRL);
    key(&mut app, Key::A, true);
    let p = position(&app);
    tick(&mut app);
    assert_eq!(position(&app), p);
    assert_eq!(editor(&app).selected, BTreeSet::from([1]));
}

#[test]
fn modeling_ad_adjusts_distance_without_strafing_or_typing_shortcut_letters() {
    for field_focused in [true, false] {
        let mut app = app();
        edit(&mut app).selected.insert(1);
        edit(&mut app).face = Some((1, 4));
        edit(&mut app)
            .panel_action(modeling::PanelAction::PushPull, &textures())
            .unwrap();
        if !field_focused {
            edit(&mut app).model.field = None;
        }
        let start = position(&app);
        key(&mut app, Key::A, true);
        app.handle_window_event(&WindowEvent::ReceivedCharacter('a'));
        assert_eq!(editor(&app).model.fields[0], "0.75");
        tick(&mut app);
        assert_eq!(position(&app), start);
        key(&mut app, Key::A, false);
        key(&mut app, Key::D, true);
        app.handle_window_event(&WindowEvent::ReceivedCharacter('d'));
        assert_eq!(editor(&app).model.fields[0], "1");
        tick(&mut app);
        assert_eq!(position(&app), start);
        let speed = editor(&app).camera_speed;
        wheel(&mut app, 1.);
        assert_ne!(position(&app), start);
        assert_eq!(editor(&app).camera_speed, speed);
        assert_eq!(editor(&app).model.fields[0], "1");
        // Finishing while D is held must not turn that press into camera movement.
        edit(&mut app)
            .panel_action(modeling::PanelAction::Apply, &textures())
            .unwrap();
        let finished = position(&app);
        tick(&mut app);
        assert_eq!(position(&app), finished);
        key(&mut app, Key::D, false);
        key(&mut app, Key::D, true);
        tick(&mut app);
        assert_ne!(position(&app), finished);
    }
}

#[test]
fn starting_modeling_disarms_already_held_strafe_but_keeps_forward_movement() {
    let mut app = app();
    key(&mut app, Key::A, true);
    {
        let e = edit(&mut app);
        e.selected.insert(1);
        e.face = Some((1, 4));
        e.panel_action(modeling::PanelAction::PushPull, &textures())
            .unwrap();
        e.model.field = None;
    }
    let start = position(&app);
    tick(&mut app);
    assert_eq!(position(&app), start);
    key(&mut app, Key::W, true);
    tick(&mut app);
    assert!(position(&app)[2] > start[2]);
    assert_eq!(position(&app)[0], start[0]);
    assert_eq!(editor(&app).model.fields[0], "1");
}
