//! Looking straight at a plane must not make visibility depend on camera translation.
use super::*;
#[test]
fn overhead_meshes_stay_visible_when_camera_is_panned_around_the_plane() {
    let textures = vec![Texture {
        name: "overhead".into(),
        image: crate::loader::texture::Texture::from_rgba8(
            "overhead",
            1,
            1,
            vec![220, 130, 60, 255],
        )
        .unwrap(),
    }];
    for offset in [0., 4000.] {
        for above in [true, false] {
            let mut doc = Document::empty();
            doc.insert(Brush::cuboid(
                0,
                [offset - 1., 0., offset - 1.],
                [offset + 1., 1., offset + 1.],
                "overhead",
            ));
            let mut e = BrushEditor::new(doc, "/tmp/bella-overhead-unused.bbrush".into(), true);
            e.set_model_panel(false);
            e.panel_action(modeling::PanelAction::XZ, &textures)
                .unwrap();
            let plane = e.model.plane.as_mut().unwrap();
            plane.origin = [offset, 0., offset];
            if !above {
                plane.n = [0., -1., 0.];
            }
            e.panel_action(modeling::PanelAction::Look, &textures)
                .unwrap();
            let (_, r) = e.views()[0];
            let extent = Extent::new(r.2 as u32, r.3 as u32).unwrap();
            let projection = Projection::new(90., extent.height_over_width(), 0.1, 20000.).unwrap();
            let scene = e.doc.scene(&textures);
            let check = |e: &BrushEditor| {
                let mut frame = vec![0; extent.pixels() * 4];
                let mut depth = vec![f32::INFINITY; extent.pixels()];
                let mut target = RenderTarget::new(extent, &mut frame, &mut depth).unwrap();
                target.clear();
                scene
                    .render(&textures, &e.camera, &projection, &mut target)
                    .unwrap();
                let count = depth.iter().filter(|z| z.is_finite()).count();
                let camera = e.camera.position;
                assert!(
                    count > 500,
                    "Mesh vanished with camera at ({}, {}, {}): only {count} rendered pixels",
                    camera.x,
                    camera.y,
                    camera.z
                );
                let p = e
                    .project([offset, if above { 1. } else { 0. }, offset], r)
                    .unwrap();
                assert!(r.contains(p.0, p.1));
                let i =
                    (p.1 - r.1) as usize * extent.dimensions().0 as usize + (p.0 - r.0) as usize;
                assert!(
                    depth[i].is_finite(),
                    "Projected face is missing at camera ({}, {}, {})",
                    camera.x,
                    camera.y,
                    camera.z
                );
            };
            for (x, z) in [
                (0., 0.),
                (0.5, 0.5),
                (1., 1.),
                (-2., 2.),
                (3., -3.),
                (-11., 0.),
                (11., 0.),
                (0., 6.),
                (0., -6.),
                (0., 0.),
            ] {
                e.camera.position.x = (offset + x) as f32;
                e.camera.position.z = (offset + z) as f32;
                check(&e);
            }
            // Exercise the actual middle-mouse pan path after Look at Plane as well.
            let p = e.project([offset, 0., offset], r).unwrap();
            e.pointer(p);
            e.mouse(MouseButton::Middle, true, false, &textures);
            e.pointer((p.0 + 80, p.1 + 80));
            e.mouse(MouseButton::Middle, false, false, &textures);
            check(&e);
        }
    }
}
#[test]
fn camera_basis_and_inverse_stay_finite_at_vertical_and_near_vertical_angles() {
    use crate::math::mat4::{matrix_look_direction, matrix_point_at, matrix_quick_inverse};
    use crate::math::vec3::Vec3;
    let up = Vec3::direction(0., 1., 0.);
    for pos in [
        Vec3::point(0., 0., 0.),
        Vec3::point(4000., 3000., 4000.),
        Vec3::point(-4000., -3000., -4000.),
    ] {
        for direction in [
            Vec3::direction(0., -1., 0.),
            Vec3::direction(0., 1., 0.),
            Vec3::direction(1e-8, -1., -1e-8),
            Vec3::direction(-1e-8, 1., 1e-8),
        ] {
            let matrix = matrix_look_direction(pos, direction, up);
            let basis: [Vec3; 3] = std::array::from_fn(|i| {
                Vec3::direction(matrix.get(i, 0), matrix.get(i, 1), matrix.get(i, 2))
            });
            for (i, a) in basis.iter().enumerate() {
                assert!(a.x.is_finite() && a.y.is_finite() && a.z.is_finite());
                assert!((a.dot(*a) - 1.).abs() < 1e-5);
                for b in basis.iter().skip(i + 1) {
                    assert!(a.dot(*b).abs() < 1e-5);
                }
            }
            let point = Vec3::point(2., 1., 8.).matrix_multiply_vector(&matrix);
            let roundtrip = point.matrix_multiply_vector(&matrix_quick_inverse(matrix));
            assert!(
                (roundtrip.x - 2.).abs() < 0.002
                    && (roundtrip.y - 1.).abs() < 0.002
                    && (roundtrip.z - 8.).abs() < 0.002
            );
        }
        let matrix = matrix_point_at(pos, pos + Vec3::direction(0., -8., 0.), up);
        assert!((0..3).all(|i| (0..3).all(|j| matrix.get(i, j).is_finite())));
    }
}

#[test]
fn selected_face_blue_outline_persists_away_from_pointer_until_deselection() {
    let mut doc = Document::empty();
    doc.insert(Brush::cuboid(0, [0.; 3], [2.; 3], "m"));
    let mut e = BrushEditor::new(doc, "/tmp/bella-face-outline-unused.bbrush".into(), true);
    e.set_workspace_size((800, 600));
    e.set_model_panel(false);
    e.maximized = Some(3);
    e.camera = Camera::new(vec([1., 1., -6.]));
    e.polygons = e
        .doc
        .brushes
        .iter()
        .map(|b| b.polygons().unwrap())
        .collect();
    let r = e.views()[0].1;
    e.pointer(e.project([1., 1., 0.], r).unwrap());
    e.pick(false);
    assert!(e.face.is_some() && e.selected.contains(&1));
    assert!(!e.face_mode);
    e.pointer((-10, -10));
    let blue_pixels = |e: &BrushEditor| {
        let mut frame = vec![0; 800 * 600 * 4];
        let mut canvas = Canvas {
            frame: &mut frame,
            width: 800,
            height: 600,
        };
        e.draw_face_hover(&mut canvas, 3, r);
        frame
            .chunks_exact(4)
            .filter(|p| *p == [180, 215, 245, 255])
            .count()
    };
    let count = blue_pixels(&e);
    assert!(
        count > 100,
        "selected face overlay rendered only {count} pixels"
    );
    e.tool = Tool::Move;
    assert_eq!(blue_pixels(&e), count);
    e.selected.clear();
    assert_eq!(blue_pixels(&e), 0);
    e.selected.insert(1);
    assert_eq!(blue_pixels(&e), count);
    e.face = None;
    assert_eq!(blue_pixels(&e), 0);
}
