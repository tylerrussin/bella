use super::*;

const MATERIAL: &str = "brick.png";
fn floor() -> Document {
    let mut doc = Document::empty();
    doc.insert(Brush::cuboid(
        0,
        [-20., -1., -20.],
        [20., 0., 20.],
        MATERIAL,
    ));
    doc
}
fn ramp(slope: f64) -> Document {
    let mut doc = floor();
    let brush = Brush::cuboid(0, [-2., 0., 0.], [2., slope * 6., 6.], MATERIAL)
        .clip(Face::new(7, [0., 1., -slope], 0., MATERIAL))
        .unwrap();
    doc.insert(brush);
    doc.insert(Brush::cuboid(
        0,
        [-2., 0., 6.],
        [2., slope * 6., 10.],
        MATERIAL,
    ));
    doc
}
fn stairs() -> Document {
    let mut doc = floor();
    for i in 0..8 {
        doc.insert(Brush::cuboid(
            0,
            [-2., 0., i as f64 * 0.625],
            [2., (i + 1) as f64 * 0.375, (i + 1) as f64 * 0.625],
            MATERIAL,
        ));
    }
    doc.insert(Brush::cuboid(0, [-2., 0., 5.], [2., 3., 10.], MATERIAL));
    doc
}
fn travel(doc: &Document, mut p: V, direction: V, distance: f64, dt: f64) -> V {
    let mut remaining = distance;
    while remaining > 1e-8 {
        let step = remaining.min(5. * dt);
        p = doc.walk(p, add(mul(direction, step), [0., -3. * dt, 0.]));
        assert!(doc.clear_at(p), "Body overlaps after walking to {p:?}");
        remaining -= step;
    }
    p
}
#[test]
fn brush_walk_ramps_and_demo_height_stairs_up_and_down() {
    for dt in [0.008, 0.016, 0.05] {
        for doc in [ramp(0.5), stairs()] {
            let top = travel(&doc, [0., 1.7, -1.], [0., 0., 1.], 7.5, dt);
            assert!(top[2] > 6.49, "Failed ascent: {top:?}");
            assert!((top[1] - 4.65).abs() < 0.01, "Wrong top height: {top:?}");
            let bottom = travel(&doc, top, [0., 0., -1.], 7.5, dt);
            assert!(bottom[2] < -0.99, "Failed descent: {bottom:?}");
            assert!(
                (bottom[1] - 1.65).abs() < 0.01,
                "Wrong bottom height: {bottom:?}"
            );
        }
    }
}
#[test]
fn brush_walk_rotated_ramp_and_step_height_boundaries() {
    for angle in [30f64, 90., 135., 225.] {
        let mut doc = ramp(0.5);
        for b in &mut doc.brushes {
            b.transform([0.; 3], [1.; 3], 1, angle, [0.; 3]).unwrap();
        }
        let direction = [angle.to_radians().sin(), 0., angle.to_radians().cos()];
        let from = add(mul(direction, -1.), [0., 1.7, 0.]);
        let top = travel(&doc, from, direction, 7.5, 0.016);
        assert!(dot(top, direction) > 6.49, "{angle}: {top:?}");
        assert!((top[1] - 4.65).abs() < 0.01, "{angle}: {top:?}");
    }
    for height in [0.375, 0.5, 0.51, 0.8] {
        let mut doc = floor();
        doc.insert(Brush::cuboid(0, [-2., 0., 0.], [2., height, 3.], MATERIAL));
        let p = travel(&doc, [0., 1.7, -1.], [0., 0., 1.], 2., 0.016);
        if height <= STEP_HEIGHT {
            assert!(p[2] > 0.99, "Step {height}: {p:?}");
            assert!((p[1] - height - 1.65).abs() < 0.01);
            let near = doc.walk([0., 1.725, -0.23], [0., 0., 0.02]);
            assert!(doc.clear_at(near));
            assert!(
                near[2] > -0.211 && (near[1] - height - 1.65).abs() < 0.01,
                "Valid supported step {height}: {near:?}"
            );
        } else {
            assert!(p[2] < -0.21, "Climbed excessive step {height}: {p:?}");
            assert!(p[1] < 1.66);
            // Ground-probe tolerance is not extra permission to climb a taller
            // riser while the eye is still slightly above its floor support.
            for eye in [1.7, 1.725] {
                let hovering = [0., eye, -0.23];
                let near = doc.walk(hovering, [0., 0., 0.02]);
                assert!(doc.clear_at(near));
                assert!(
                    near[2] < -0.21 && near[1] <= hovering[1],
                    "Probe increased step limit {height}: {near:?}"
                );
            }
        }
    }
}
#[test]
fn brush_walk_slope_limit_and_airborne_or_wall_climbing_rejected() {
    for slope in [1., 1.1, 2.] {
        let doc = ramp(slope);
        let p = travel(&doc, [0., 1.7, -1.], [0., 0., 1.], 2., 0.016);
        if slope <= 1. {
            assert!(p[2] > 0.99, "45-degree ramp blocked: {p:?}");
        } else {
            assert!(p[2] < 0., "Climbed steep ramp {slope}: {p:?}");
            assert!(p[1] < 1.66);
        }
    }
    let mut wall = floor();
    wall.insert(Brush::cuboid(0, [-2., 0., 0.], [2., 8., 1.], MATERIAL));
    let mut p = [0., 1.7, -1.];
    for _ in 0..500 {
        p = wall.walk(p, [0., -0.03, 0.08]);
        assert!(wall.clear_at(p));
        assert!(p[1] <= 1.7);
        assert!(p[2] < -0.21);
    }
    let doc = stairs();
    let from = [0., 1.85, -0.3];
    let p = doc.walk(from, [0., 0., 0.2]);
    assert!(doc.clear_at(p));
    assert_eq!(p[1], from[1]);
    assert!(p[2] < -0.21, "Airborne step: {p:?}");
}
#[test]
fn brush_walk_swept_step_clearance_and_ceiling_limited_ramp() {
    let mut blocked = stairs();
    blocked.insert(Brush::cuboid(0, [-3., 1.9, -2.], [3., 1.901, 4.], MATERIAL));
    let p = travel(&blocked, [0., 1.7, -1.], [0., 0., 1.], 3., 0.05);
    assert!(p[2] < -0.21, "Stepped through thin overhead: {p:?}");
    assert!(p[1] < 1.71);
    let mut wall = stairs();
    wall.insert(Brush::cuboid(0, [-3., 0., 0.02], [3., 5., 0.021], MATERIAL));
    let p = travel(&wall, [0., 1.7, -1.], [0., 0., 1.], 3., 0.05);
    assert!(p[2] < -0.19, "Stepped through thin wall: {p:?}");
    let mut ramp = ramp(0.25);
    ramp.insert(Brush::cuboid(0, [-3., 2.5, -2.], [3., 2.501, 4.], MATERIAL));
    let p = travel(&ramp, [0., 1.7, -1.], [0., 0., 1.], 5., 0.016);
    assert!(
        p[2] > 2.,
        "Shallow ramp blocked by full step-height probe: {p:?}"
    );
    assert!(p[2] < 3.1, "Walked through ramp ceiling: {p:?}");
    assert!(p[1] + ABOVE_EYE < 2.501);
    let mut across = stairs();
    across.insert(Brush::cuboid(0, [-3., 2., 0.3], [3., 2.001, 4.], MATERIAL));
    let p = travel(&across, [0., 1.7, -1.], [0., 0., 1.], 3., 0.016);
    assert!(p[2] < 0.081, "Forward step swept through overhead: {p:?}");
}
#[test]
fn brush_walk_edges_fall_and_contacts_remain_clear() {
    let mut doc = floor();
    doc.insert(Brush::cuboid(0, [-2., 0., -2.], [2., 2., 0.], MATERIAL));
    let p = doc.walk([0., 3.65, -0.5], [0., -0.03, 1.]);
    assert!(p[2] > 0.49);
    assert!(p[1] > 3.5, "Snapped down a large ledge: {p:?}");
    assert!(doc.clear_at(p));
    let mut fallen = p;
    for _ in 0..100 {
        fallen = doc.walk(fallen, [0., -0.03, 0.]);
        assert!(doc.clear_at(fallen));
    }
    assert!((fallen[1] - 1.65).abs() < 0.01);
    // Oblique wall/corner contacts and large deltas exercise the full segment,
    // not just endpoints. Sliding tangentially along an occupied corner stays clear.
    let mut wall = Brush::cuboid(0, [-0.1, 0., -4.], [0.1, 6., 4.], MATERIAL);
    wall.transform([3., 0., 0.], [1.; 3], 1, 33., [0.; 3])
        .unwrap();
    doc.insert(wall);
    for from in [[-3., 1.7, -3.], [-3., 1.7, 0.], [-3., 1.7, 3.]] {
        let mut p = from;
        assert!(doc.clear_at(p));
        for delta in [
            [40., -0.1, 10.],
            [-2., -0.1, 10.],
            [2., 8., 0.],
            [f64::NAN, 0., 0.],
        ] {
            let previous = p;
            p = doc.walk(p, delta);
            assert!(doc.clear_at(p), "{previous:?} + {delta:?} -> {p:?}");
        }
    }
}

fn textures() -> Vec<Texture> {
    ["brick.png", "steel.png", "stone.png", "ceiling.png"]
        .into_iter()
        .map(|name| Texture {
            name: name.into(),
            image: crate::loader::texture::Texture::from_rgba8(
                name,
                1,
                1,
                vec![180, 140, 100, 255],
            )
            .unwrap(),
        })
        .collect()
}
#[test]
fn brush_walk_actual_demo_stairs_walkway_and_unsupported_ramp_crest() {
    let doc = crate::brush_io::demonstration(&textures());
    doc.validate().unwrap();
    // Approach the first tread from the side inside room two, then climb all
    // eight .375 risers and the final .5 rise onto the walkway's top surface.
    let first = travel(&doc, [-3., 1.7, 12.35], [-1., 0., 0.], 2., 0.016);
    assert!((first[1] - 2.025).abs() < 0.01, "First tread: {first:?}");
    let walkway = travel(&doc, first, [0., 0., 1.], 5.25, 0.016);
    assert!(walkway[2] > 17.59, "Demo staircase: {walkway:?}");
    assert!((walkway[1] - 5.15).abs() < 0.01, "Walkway top: {walkway:?}");
    let first = travel(&doc, walkway, [0., 0., -1.], 5.25, 0.016);
    let floor = travel(&doc, first, [1., 0., 0.], 2., 0.016);
    assert!((floor[1] - 1.65).abs() < 0.01, "Stair descent: {floor:?}");
    let top = travel(&doc, [4.5, 1.7, -1.], [0., 0., 1.], 6.5, 0.016);
    assert!(top[2] > 5.49 && top[1] > 4.4, "Actual ramp ascent: {top:?}");
    let bottom = travel(&doc, top, [0., 0., -1.], 6.5, 0.016);
    assert!((bottom[1] - 1.65).abs() < 0.01);
    let mut p = top;
    let mut departed = false;
    for _ in 0..40 {
        let before = p;
        p = doc.walk(p, [0., -0.03, 0.05]);
        assert!(doc.clear_at(p));
        if before[2] > 6.3 {
            departed = true;
            assert!(
                p[1] <= before[1] + EPS,
                "Rose after losing support: {before:?} -> {p:?}"
            );
        }
    }
    assert!(departed && p[2] > 7.4, "Ramp crest blocked: {p:?}");
    for _ in 0..180 {
        p = doc.walk(p, [0., -0.03, 0.]);
        assert!(doc.clear_at(p));
    }
    assert!(
        (p[1] - 1.65).abs() < 0.01,
        "Unsupported ramp edge did not fall: {p:?}"
    );
}
#[test]
fn brush_walk_tangent_contacts_and_f32_camera_clearance() {
    let mut doc = floor();
    doc.insert(Brush::cuboid(0, [1., 0., 1.], [2., 4., 2.], MATERIAL));
    let from = [0., 1.7, 1. - HALF_WIDTH + EPS];
    assert!(doc.clear_at(from));
    let p = doc.walk(from, [2., 0., 0.]);
    assert!(doc.clear_at(p));
    assert!(
        p[0] > 0.7 && p[0] < 0.781,
        "Tangent contact failed to sweep safely: {p:?}"
    );
    // Camera coordinates are f32, including near the document's world limit.
    let mut step = stairs();
    for b in &mut step.brushes {
        b.transform([4000., 0., 0.], [1.; 3], 1, 0., [0.; 3])
            .unwrap();
    }
    let mut p = [4000., 1.7, -1.];
    for _ in 0..100 {
        let next = step.walk(p, [0., -0.048, 0.08]);
        p = next.map(|v| v as f32 as f64);
        assert!(step.clear_at(p), "Camera conversion overlapped: {p:?}");
    }
    assert!(p[2] > 6.9 && p[1] > 4.64);
}
#[test]
fn brush_walk_preview_input_climbs_and_preserves_flight() {
    use crate::{
        app::{App, CaptureMode, HostAction},
        renderer::Extent,
    };
    use winit::event::{ElementState as State, VirtualKeyCode as Key};
    let mut doc = stairs();
    doc.spawn = [0., 1.7, -1.];
    let path =
        std::env::temp_dir().join(format!("bella-walk-preview-{}.bbrush", std::process::id()));
    doc.save(&path).unwrap();
    let mut app = App::brush_with_textures(Extent::default(), path.clone(), textures()).unwrap();
    assert_eq!(
        app.handle_key(Key::Tab, State::Pressed, false),
        HostAction::Capture
    );
    assert!(app.capture_result(Some(CaptureMode::Locked)));
    app.handle_key(Key::G, State::Pressed, false);
    app.handle_key(Key::G, State::Released, false);
    assert!(!app.builder.as_ref().unwrap().brush.as_ref().unwrap().flight);
    app.handle_key(Key::W, State::Pressed, false);
    for _ in 0..30 {
        app.update(std::time::Duration::from_millis(50));
        let p = app.camera().position;
        assert!(doc.clear_at([p.x as f64, p.y as f64, p.z as f64]));
    }
    let top = app.camera().position;
    assert!(
        top.z > 6.49 && (top.y - 4.65).abs() < 0.01,
        "Preview stairs: {:?}",
        [top.x, top.y, top.z]
    );
    app.handle_key(Key::W, State::Released, false);
    app.handle_key(Key::E, State::Pressed, false);
    app.update(std::time::Duration::from_millis(50));
    assert!(
        (app.camera().position.y - top.y).abs() < 0.01,
        "Walking unexpectedly flew upward"
    );
    app.handle_key(Key::E, State::Released, false);
    app.handle_key(Key::S, State::Pressed, false);
    for _ in 0..30 {
        app.update(std::time::Duration::from_millis(50));
        let p = app.camera().position;
        assert!(doc.clear_at([p.x as f64, p.y as f64, p.z as f64]));
    }
    app.handle_key(Key::S, State::Released, false);
    assert!((app.camera().position.y - 1.65).abs() < 0.01);
    app.handle_key(Key::G, State::Pressed, false);
    assert!(app.builder.as_ref().unwrap().brush.as_ref().unwrap().flight);
    let y = app.camera().position.y;
    app.handle_key(Key::E, State::Pressed, false);
    app.update(std::time::Duration::from_millis(50));
    assert!(app.camera().position.y > y + 0.2);
    let editor = app.builder.as_ref().unwrap().brush.as_ref().unwrap();
    assert_eq!(editor.doc, doc);
    assert!(!editor.dirty());
    std::fs::remove_file(path).unwrap();
}

fn quarter_unit_stairs(triangulated: bool) -> Document {
    let mut doc = floor();
    if triangulated {
        let mut points = vec![[-2., 0., 0.], [-2., 0., 2.], [-2., 2., 2.]];
        for i in (1..=8).rev() {
            points.push([-2., i as f64 * 0.25, (i - 1) as f64 * 0.25]);
            if i > 1 {
                points.push([-2., (i - 1) as f64 * 0.25, (i - 1) as f64 * 0.25]);
            }
        }
        for part in crate::brush::modeling::profile_parts(&points, [1., 0., 0.]).unwrap() {
            doc.insert(
                crate::brush::modeling::extrude(
                    &part,
                    [1., 0., 0.],
                    4.,
                    MATERIAL,
                    Classification::Architectural,
                )
                .unwrap(),
            );
        }
    } else {
        for i in 0..8 {
            doc.insert(Brush::cuboid(
                0,
                [-2., 0., i as f64 * 0.25],
                [2., (i + 1) as f64 * 0.25, (i + 1) as f64 * 0.25],
                MATERIAL,
            ));
        }
    }
    doc.insert(Brush::cuboid(0, [-2., 0., 2.], [2., 2., 6.], MATERIAL));
    doc
}
#[test]
fn quarter_unit_treads_and_risers_walk_consistently_for_boxes_and_drawn_extrusions() {
    for triangulated in [false, true] {
        for dt in [0.008, 0.016, 0.05] {
            let doc = quarter_unit_stairs(triangulated);
            let top = travel(&doc, [0., 1.7, -1.], [0., 0., 1.], 4.5, dt);
            assert!(
                top[2] > 3.49 && (top[1] - 3.65).abs() < 0.01,
                "triangulated={triangulated}, dt={dt}, top={top:?}"
            );
            let bottom = travel(&doc, top, [0., 0., -1.], 4.5, dt);
            assert!(
                bottom[2] < -0.99 && (bottom[1] - 1.65).abs() < 0.01,
                "triangulated={triangulated}, dt={dt}, bottom={bottom:?}"
            );
        }
    }
}

#[test]
fn quarter_unit_stairs_walk_at_rotations_and_f32_camera_positions() {
    for triangulated in [false, true] {
        for angle in [0f64, 15., 30., 45., 60., 90., 135., 180., 225., 270., 315.] {
            for dt in [0.008, 0.016, 0.05] {
                let mut doc = quarter_unit_stairs(triangulated);
                for b in &mut doc.brushes {
                    b.transform([4000., 0., 0.], [1.; 3], 1, angle, [0.; 3])
                        .unwrap();
                }
                let direction = [angle.to_radians().sin(), 0., angle.to_radians().cos()];
                let mut p = add([4000., 1.7, 0.], mul(direction, -1.));
                p = p.map(|v| v as f32 as f64);
                let frames = (4.5f64 / (5. * dt)).ceil() as usize;
                for _ in 0..frames {
                    p = doc
                        .walk(p, add(mul(direction, 5. * dt), [0., -3. * dt, 0.]))
                        .map(|v| v as f32 as f64);
                    assert!(
                        doc.clear_at(p),
                        "body overlap: triangulated={triangulated}, angle={angle}, dt={dt}, p={p:?}"
                    );
                }
                let along = dot(sub(p, [4000., 0., 0.]), direction);
                assert!(
                    along > 3.4 && (p[1] - 3.65).abs() < 0.01,
                    "triangulated={triangulated}, angle={angle}, dt={dt}, along={along}, p={p:?}"
                );
            }
        }
    }
}
