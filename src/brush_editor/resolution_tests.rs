use super::*;

fn textures() -> Vec<Texture> {
    (0..80)
        .map(|i| Texture {
            name: format!("material{i}.png"),
            image: crate::loader::texture::Texture::from_rgba8(
                "resolution-test",
                1,
                1,
                vec![120, 140, 160, 255],
            )
            .unwrap(),
        })
        .collect()
}
fn editor() -> BrushEditor {
    let mut doc = Document::empty();
    doc.insert(Brush::cuboid(0, [-1.; 3], [1.; 3], "material0.png"));
    let mut editor = BrushEditor::new(doc, "/tmp/bella-resolution-test.bbrush".into(), true);
    editor.set_four_view_layout(true);
    editor.set_model_panel(false);
    editor.camera = Camera::new(vec([0., 0., -5.]));
    editor
}
#[test]
fn brush_resolution_reflows_geometry_and_picks_beyond_old_bounds() {
    let t = textures();
    let mut e = editor();
    e.set_workspace_size((1280, 960));
    let r = e.views().into_iter().find(|(v, _)| *v == 3).unwrap().1;
    assert_eq!((r.0, r.1, r.2, r.3), (640, 480, 640, 416));
    e.pointer((r.0 + r.2 / 2, r.1 + r.3 / 2));
    e.mouse(MouseButton::Left, true, false, &t);
    assert_eq!(e.selected, BTreeSet::from([1]));
    let top = e.views()[0].1;
    let a = e.world((100, 100), 0, top, false);
    let b = e.world((116, 100), 0, top, false);
    assert_eq!(b[0] - a[0], 1.); // Extra pixels expand construction area, not zoom.
    let mut frame = vec![0; 1280 * 960 * 4];
    e.render(&mut frame, (1280, 960), &t);
    assert!(frame.chunks_exact(4).all(|p| p[3] == 255));
    if let Ok(path) = std::env::var("BELLA_RESOLUTION_FRAME") {
        image::save_buffer(path, &frame, 1280, 960, image::ColorType::Rgba8).unwrap();
    }
    e.key(Key::Space, false, &t);
    let r = e.views()[0].1;
    assert_eq!((r.0, r.1, r.2, r.3), (0, 64, 1280, 832));
}
#[test]
fn brush_resolution_resize_cancels_edit_without_losing_redo() {
    let t = textures();
    let mut e = editor();
    e.selected.insert(1);
    e.execute("move 1 0 0", &t).unwrap();
    e.key(Key::Z, true, &t);
    let before = e.doc.clone();
    e.tool = Tool::Move;
    e.pointer((100, 100));
    e.mouse(MouseButton::Left, true, false, &t);
    e.pointer((132, 100));
    assert_ne!(e.doc, before);
    e.set_workspace_size((1365, 767));
    assert_eq!(e.doc, before);
    assert!(!e.dirty());
    assert_eq!(e.redo.len(), 1);
    assert!(e.gesture.is_none());
    for y in 64..703 {
        for x in [0, 681, 682, 1364] {
            assert_eq!(
                e.views().iter().filter(|(_, r)| r.contains(x, y)).count(),
                1
            );
        }
    }
}
#[test]
fn brush_resolution_toolbar_and_material_hit_regions_reflow() {
    let t = textures();
    let mut e = editor();
    e.set_workspace_size((1280, 960));
    e.pointer((1250, 12));
    e.mouse(MouseButton::Left, true, false, &t);
    assert!(e.command.is_some());
    e.cancel();
    e.palette = true;
    e.pointer((6 * 160 + 20, 90 + 6 * 84 + 20));
    e.mouse(MouseButton::Left, true, false, &t);
    assert_eq!(e.current, 54); // Seventh column/row beyond the old 5x5 palette.
    e.palette = false;
    e.set_workspace_size((1365, 767));
    e.pointer((1365 / 8, 12)); // Exact start of second drawn toolbar cell.
    e.mouse(MouseButton::Left, true, false, &t);
    assert_eq!(e.command.as_deref(), Some("open "));
}
#[test]
fn brush_resolution_app_resizes_edit_and_preview_buffers_together() {
    let t = textures();
    let path = std::env::temp_dir().join(format!(
        "bella-resolution-app-{}.bbrush",
        std::process::id()
    ));
    let mut app =
        crate::app::App::brush_with_textures(Extent::new(1280, 960).unwrap(), path, t).unwrap();
    {
        let e = app.builder.as_mut().unwrap().brush.as_mut().unwrap();
        *e = editor();
        e.set_workspace_size((1280, 960));
    }
    let extent = Extent::new(1365, 767).unwrap();
    app.resize_builder_frame(extent);
    let mut frame = vec![0; extent.pixels() * 4];
    app.render(&mut frame).unwrap();
    let (x, y) = (1023, 543);
    assert_eq!(
        crate::presentation::frame_position(
            extent,
            crate::presentation::fit(extent, crate::presentation::Size::new(1365, 767)),
            x as f64,
            y as f64
        ),
        Some((x, y))
    );
    app.pointer(Some((x, y)));
    app.handle_key(Key::Tab, winit::event::ElementState::Pressed, false);
    app.render(&mut frame).unwrap();
    assert!(frame.chunks_exact(4).all(|p| p[3] == 255));
}
