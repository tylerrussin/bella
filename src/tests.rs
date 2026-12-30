use crate::camera::Camera;
use crate::geometry::{Mesh, Triangle};
use crate::input::InputState;
use crate::math::mat4::{Projection, identity, matrix_point_at, matrix_quick_inverse, translation};
use crate::math::vec2::Vec2;
use crate::math::vec3::Vec3;
use crate::renderer::{
    Extent, LayoutError, RenderTarget, TextureView, fill_triangle, render_mesh,
    triangle_clip_against_plane,
};
use winit::event::DeviceEvent;

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-5, "{actual} != {expected}");
}

fn same_position(actual: Vec3, expected: Vec3) {
    close(actual.x, expected.x);
    close(actual.y, expected.y);
    close(actual.z, expected.z);
    close(actual.w, expected.w);
}

#[test]
fn normalization_handles_zero_and_preserves_homogeneous_coordinate() {
    same_position(Vec3::default().normalize(), Vec3::default());
    let vector = Vec3 {
        x: 3.0,
        y: 4.0,
        z: 0.0,
        w: 0.0,
    }
    .normalize();
    same_position(
        vector,
        Vec3 {
            x: 0.6,
            y: 0.8,
            z: 0.0,
            w: 0.0,
        },
    );
    close(vector.length(), 1.0);
}

#[test]
fn cross_product_matches_camera_coordinate_orientation() {
    same_position(
        Vec3::new(0.0, 1.0, 0.0).cross(Vec3::new(0.0, 0.0, 1.0)),
        Vec3::new(1.0, 0.0, 0.0),
    );
}

#[test]
fn identity_and_translation_transform_points_but_not_directions() {
    let point = Vec3::new(2.0, 3.0, 4.0);
    same_position(point.matrix_multiply_vector(&identity()), point);
    same_position(
        point.matrix_multiply_vector(&translation(5.0, -2.0, 1.0)),
        Vec3::new(7.0, 1.0, 5.0),
    );
    let direction = Vec3 { w: 0.0, ..point };
    same_position(
        direction.matrix_multiply_vector(&translation(5.0, -2.0, 1.0)),
        direction,
    );
}

#[test]
fn camera_transform_inverse_round_trips_a_point() {
    let pos = Vec3::new(2.0, 3.0, -4.0);
    let target = Vec3::new(3.0, 3.5, -1.0);
    let point = Vec3::new(-1.0, 2.0, 5.0);
    let world = matrix_point_at(pos, target, Vec3::new(0.0, 1.0, 0.0));
    let transformed = point.matrix_multiply_vector(&world);
    same_position(
        transformed.matrix_multiply_vector(&matrix_quick_inverse(world)),
        point,
    );
}

#[test]
fn camera_basis_is_horizontal_and_pitch_is_clamped() {
    let mut camera = Camera::new(Vec3::default());
    same_position(
        camera.forward(),
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            w: 0.0,
        },
    );
    same_position(
        camera.right(),
        Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        },
    );
    camera.rotate(0.7, 100.0);
    close(camera.pitch, 1.5);
    close(camera.forward().y, 0.0);
    close(camera.forward().length(), 1.0);
    close(camera.forward().dot(camera.right()), 0.0);
    camera.rotate(0.0, -100.0);
    close(camera.pitch, -1.5);
}

#[test]
fn mouse_motion_accumulates_and_is_consumed_once() {
    let mut input = InputState::new();
    input.handle_device_event(&DeviceEvent::MouseMotion { delta: (3.0, -2.0) });
    input.handle_device_event(&DeviceEvent::MouseMotion { delta: (-1.0, 5.0) });
    assert_eq!(input.take_mouse_delta(), (2.0, 3.0));
    assert_eq!(input.take_mouse_delta(), (0.0, 0.0));
}

fn clip(triangle: &Triangle) -> Vec<Triangle> {
    let mut first = Triangle::default();
    let mut second = Triangle::default();
    let count = triangle_clip_against_plane(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        triangle,
        &mut first,
        &mut second,
    );
    [first, second].into_iter().take(count).collect()
}

#[test]
fn clipping_handles_all_classifications_and_plane_boundary() {
    for (depths, expected_count) in [
        ([-1.0, -1.0, -1.0], 0),
        ([1.0, 1.0, 1.0], 1),
        ([1.0, -1.0, -1.0], 1),
        ([1.0, 1.0, -1.0], 2),
        ([0.0, 1.0, 1.0], 1),
    ] {
        let triangle = Triangle {
            p: [
                Vec3::new(0.0, 0.0, depths[0]),
                Vec3::new(2.0, 0.0, depths[1]),
                Vec3::new(0.0, 2.0, depths[2]),
            ],
            c: 0.7,
            avg_z: 12.0,
            ..Triangle::default()
        };
        let output = clip(&triangle);
        assert_eq!(output.len(), expected_count);
        for clipped in output {
            assert!(clipped.p.iter().all(|p| p.z >= 0.0));
            close(clipped.c, 0.7);
            close(clipped.avg_z, 12.0);
        }
    }
}

#[test]
fn clipping_interpolates_uv_and_reciprocal_w_at_intersections() {
    let triangle = Triangle {
        p: [
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(2.0, 0.0, -1.0),
            Vec3::new(0.0, 2.0, -1.0),
        ],
        uv: [
            Vec2 {
                u: 0.0,
                v: 0.0,
                w: 1.0,
            },
            Vec2 {
                u: 1.0,
                v: 0.0,
                w: 3.0,
            },
            Vec2 {
                u: 0.0,
                v: 1.0,
                w: 5.0,
            },
        ],
        ..Triangle::default()
    };
    let output = clip(&triangle);
    assert_eq!(output.len(), 1);
    close(output[0].uv[1].u, 0.5);
    close(output[0].uv[1].v, 0.0);
    close(output[0].uv[1].w, 2.0);
    close(output[0].uv[2].u, 0.0);
    close(output[0].uv[2].v, 0.5);
    close(output[0].uv[2].w, 3.0);
    same_position(output[0].p[1], Vec3::new(1.0, 0.0, 0.0));
    same_position(output[0].p[2], Vec3::new(0.0, 1.0, 0.0));
}

#[test]
fn obj_loader_maps_one_based_vertex_and_uv_indices() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/triangle.obj");
    let mesh = crate::loader::load_obj(path).unwrap();
    assert_eq!(mesh.tris.len(), 1);
    same_position(mesh.tris[0].p[1], Vec3::new(2.0, 0.0, 0.0));
    same_position(mesh.tris[0].p[2], Vec3::new(0.0, 2.0, 0.0));
    close(mesh.tris[0].uv[1].u, 1.0);
    close(mesh.tris[0].uv[2].v, 1.0);
    close(mesh.tris[0].uv[2].w, 1.0);
}

#[test]
fn clearing_frame_sets_opaque_black() {
    let mut frame = [123; 16];
    RenderTarget::new(Extent::new(2, 2).unwrap(), &mut frame, &mut [0.0; 4])
        .unwrap()
        .clear();
    assert!(frame.chunks_exact(4).all(|p| p == [0, 0, 0, 255]));
}

fn screen_triangle(z: f32) -> Triangle {
    Triangle {
        p: [
            Vec3::new(0.0, 0.0, z),
            Vec3::new(4.0, 0.0, z),
            Vec3::new(0.0, 4.0, z),
        ],
        c: 1.0,
        ..Triangle::default()
    }
}

#[test]
fn nearer_textured_triangle_wins_in_either_draw_order() {
    for near_first in [false, true] {
        let mut frame = [0; 64];
        let mut depth = [f32::INFINITY; 16];
        let mut target =
            RenderTarget::new(Extent::new(4, 4).unwrap(), &mut frame, &mut depth).unwrap();
        target.clear();
        let near = screen_triangle(0.2);
        let far = screen_triangle(0.8);
        let red = vec![255, 0, 0, 255];
        let blue = vec![0, 0, 255, 255];
        let draws = if near_first {
            [(&near, &red), (&far, &blue)]
        } else {
            [(&far, &blue), (&near, &red)]
        };
        for (tri, texture) in draws {
            fill_triangle(&mut target, tri, TextureView::new(1, 1, texture).unwrap());
        }
        assert_eq!(&frame[0..4], &[255, 0, 0, 255]);
        close(depth[0], 0.2);
        assert_eq!(&frame[60..64], &[0, 0, 0, 255]);
        assert!(depth[15].is_infinite());
    }
}

#[test]
fn degenerate_triangle_leaves_frame_and_depth_untouched() {
    let mut frame = [17; 64];
    let mut depth = [f32::INFINITY; 16];
    let mut target = RenderTarget::new(Extent::new(4, 4).unwrap(), &mut frame, &mut depth).unwrap();
    fill_triangle(
        &mut target,
        &Triangle::default(),
        TextureView::new(1, 1, &[255; 4]).unwrap(),
    );
    assert_eq!(frame, [17; 64]);
    assert!(depth.iter().all(|d| d.is_infinite()));
}

#[test]
fn full_pipeline_draws_visible_geometry_and_resets_next_frame() {
    let triangle = Triangle {
        p: [
            Vec3::new(-4.0, -4.0, 0.0),
            Vec3::new(0.0, 4.0, 0.0),
            Vec3::new(4.0, -4.0, 0.0),
        ],
        ..Triangle::default()
    };
    let mut mesh = Mesh {
        tris: vec![triangle],
    };
    let mut frame = vec![99; 16 * 16 * 4];
    let mut depth = vec![0.0; 16 * 16];
    let projection = Projection::new(90.0, 1.0, 0.1, 1000.0).unwrap();
    let texture = vec![100, 150, 200, 255];
    for visible in [true, false] {
        if !visible {
            mesh.tris.clear();
        }
        let mut target =
            RenderTarget::new(Extent::new(16, 16).unwrap(), &mut frame, &mut depth).unwrap();
        target.clear();
        render_mesh(
            &mut target,
            &mesh,
            Vec3::default(),
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
                w: 0.0,
            },
            &projection,
            &crate::app::DemoConfig::legacy_world(0.0),
            TextureView::new(1, 1, &texture).unwrap(),
        );
        if visible {
            assert!(frame.chunks_exact(4).any(|p| p == [100, 150, 200, 255]));
            assert!(depth.iter().any(|d| d.is_finite()));
        } else {
            assert!(frame.chunks_exact(4).all(|p| p == [0, 0, 0, 255]));
            assert!(depth.iter().all(|d| *d == f32::INFINITY));
        }
    }
}

const REFERENCE_FILES: [&str; 5] = [
    "scene.obj",
    "orientation.png",
    "README.md",
    "LICENSE",
    "SHA256SUMS",
];

fn reference_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/reference")
        .join(name)
}

#[test]
fn reference_assets_fit_the_textured_triangle_subset() {
    let obj = std::fs::read_to_string(reference_path("scene.obj")).unwrap();
    assert!(obj.len() < 4096);
    let (mut positions, mut uvs, mut faces) = (0, 0, 0);
    for line in obj.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        match fields[0] {
            "#" | "o" => {}
            "v" | "vt" => {
                assert_eq!(fields.len(), if fields[0] == "v" { 4 } else { 3 });
                assert!(
                    fields[1..]
                        .iter()
                        .all(|s| s.parse::<f32>().unwrap().is_finite())
                );
                if fields[0] == "v" {
                    positions += 1;
                } else {
                    uvs += 1;
                }
            }
            "f" => {
                assert_eq!(fields.len(), 4);
                for field in &fields[1..] {
                    let indices: Vec<usize> =
                        field.split('/').map(|s| s.parse().unwrap()).collect();
                    assert_eq!(indices.len(), 2);
                    assert!((1..=positions).contains(&indices[0]));
                    assert!((1..=uvs).contains(&indices[1]));
                }
                faces += 1;
            }
            unexpected => panic!("unsupported reference record: {unexpected}"),
        }
    }
    assert_eq!((positions, uvs, faces), (32, 4, 16));
    let mesh = crate::loader::load_obj(reference_path("scene.obj")).unwrap();
    assert_eq!(mesh.tris.len(), faces);
    for tri in &mesh.tris {
        assert!((tri.p[1] - tri.p[0]).cross(tri.p[2] - tri.p[0]).length() > 0.0);
        for p in tri.p {
            assert!((-6.0..=6.0).contains(&p.x));
            assert!((0.0..=5.0).contains(&p.y));
            assert!((3.0..=14.0).contains(&p.z));
        }
        for uv in tri.uv {
            assert!((0.0..=1.0).contains(&uv.u));
            assert!((0.0..=1.0).contains(&uv.v));
            close(uv.w, 1.0);
        }
    }
    assert!(
        std::fs::metadata(reference_path("orientation.png"))
            .unwrap()
            .len()
            < 1024
    );
    let texture = image::open(reference_path("orientation.png"))
        .unwrap()
        .to_rgba8();
    assert_eq!(texture.dimensions(), (32, 32));
    assert_eq!(texture.as_raw().len(), 4096);
    assert!(texture.pixels().all(|p| p[3] == 255));
    for (x, y, expected) in [
        (0, 0, [220, 50, 50, 255]),
        (31, 0, [50, 200, 80, 255]),
        (0, 31, [50, 90, 220, 255]),
        (31, 31, [240, 200, 40, 255]),
        (3, 3, [255; 4]),
        (10, 11, [255; 4]),
        (10, 3, [220, 50, 50, 255]),
    ] {
        assert_eq!(texture.get_pixel(x, y).0, expected);
    }
}

#[test]
fn reference_pose_shows_orientation_and_foreground_occlusion() {
    let mesh = crate::loader::load_obj(reference_path("scene.obj")).unwrap();
    let texture = image::open(reference_path("orientation.png"))
        .unwrap()
        .to_rgba8();
    let mut frame = vec![0; 800 * 600 * 4];
    let mut depth = vec![f32::INFINITY; 800 * 600];
    let projection =
        Projection::new(90.0, Extent::default().height_over_width(), 0.1, 1000.0).unwrap();
    let mut target = RenderTarget::new(Extent::default(), &mut frame, &mut depth).unwrap();
    target.clear();
    render_mesh(
        &mut target,
        &mesh,
        Vec3::new(0.0, 1.7, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        &projection,
        &identity(),
        TextureView::new(32, 32, texture.as_raw()).unwrap(),
    );
    for (x, y, expected) in [
        (300, 230, [220, 50, 50, 255]),
        (500, 230, [50, 200, 80, 255]),
        (300, 320, [50, 90, 220, 255]),
        (500, 320, [240, 200, 40, 255]),
        (0, 0, [0, 0, 0, 255]),
    ] {
        let offset = (y * 800 + x) * 4;
        assert_eq!(&frame[offset..offset + 4], &expected);
    }
    for (x, y, z) in [(400, 340, 6.0), (400, 280, 14.0)] {
        let projected = Vec3::new(0.0, 0.0, z).matrix_multiply_vector(projection.matrix());
        close(depth[y * 800 + x], projected.z / projected.w);
    }
}

struct ReferenceTemp(std::path::PathBuf);

impl ReferenceTemp {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        loop {
            let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("bella-ce003-{}-{id}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("temporary destination: {e}"),
            }
        }
    }
}

impl Drop for ReferenceTemp {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn reference_setup_from_isolated_snapshot_preserves_occupied_destinations() {
    let temp = ReferenceTemp::new();
    let snapshot = temp.0.join("snapshot");
    std::fs::create_dir_all(snapshot.join("assets/reference")).unwrap();
    std::fs::create_dir(snapshot.join("scripts")).unwrap();
    for name in REFERENCE_FILES {
        std::fs::copy(
            reference_path(name),
            snapshot.join("assets/reference").join(name),
        )
        .unwrap();
    }
    let script = snapshot.join("scripts/setup-reference-assets.sh");
    std::fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/setup-reference-assets.sh"),
        &script,
    )
    .unwrap();
    let export = |destination: &std::path::Path| {
        std::process::Command::new("bash")
            .arg(&script)
            .arg(destination)
            .current_dir(&temp.0)
            .output()
            .unwrap()
    };
    for folder in ["absent", "empty", "unrelated"] {
        let destination = temp.0.join(folder);
        if folder != "absent" {
            std::fs::create_dir(&destination).unwrap();
        }
        if folder == "unrelated" {
            std::fs::write(destination.join("private-art.obj"), b"unrelated artwork").unwrap();
        }
        let output = export(&destination);
        assert!(output.status.success(), "{output:?}");
        for name in REFERENCE_FILES {
            assert_eq!(
                std::fs::read(destination.join(name)).unwrap(),
                std::fs::read(reference_path(name)).unwrap()
            );
        }
        if folder == "unrelated" {
            assert_eq!(
                std::fs::read(destination.join("private-art.obj")).unwrap(),
                b"unrelated artwork"
            );
        }
        assert!(!export(&destination).status.success());
    }
    for name in REFERENCE_FILES {
        let destination = temp.0.join(format!("conflict-{name}"));
        std::fs::create_dir(&destination).unwrap();
        std::fs::write(destination.join(name), b"existing artwork").unwrap();
        let output = export(&destination);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Refusing to overwrite"));
        assert_eq!(
            std::fs::read(destination.join(name)).unwrap(),
            b"existing artwork"
        );
        assert_eq!(std::fs::read_dir(&destination).unwrap().count(), 1);
    }
    #[cfg(unix)]
    {
        let destination = temp.0.join("symlink");
        std::fs::create_dir(&destination).unwrap();
        std::os::unix::fs::symlink(temp.0.join("missing"), destination.join("scene.obj")).unwrap();
        assert!(!export(&destination).status.success());
        assert!(destination.join("scene.obj").is_symlink());
        assert!(!temp.0.join("missing").exists());
    }
    // A damaged source must fail before even creating the export directory.
    std::fs::write(snapshot.join("assets/reference/scene.obj"), b"corrupt").unwrap();
    let destination = temp.0.join("corrupt-source");
    assert!(!export(&destination).status.success());
    assert!(!destination.exists());
}

const OBJ_ATTRIBUTES: &str = "v 0 0 0\nv 2 0 0\nv 0 2 0\nvt 0 0\nvt 1 0\nvt 0 1\n";

fn obj_error(text: &str) -> crate::loader::obj::ObjError {
    match crate::loader::obj::parse_obj(text.as_bytes(), "fixture.obj") {
        Ok(_) => panic!("unexpected successful OBJ: {text}"),
        Err(error) => error,
    }
}

#[test]
fn obj_parser_preserves_mapping_comments_and_ignored_metadata() {
    let text = format!(
        "# comment\n\nmtllib ignored.mtl\no mesh\ng group\ns off\nusemtl ignored\nvn ignored\n{}f 3/2/999 1/3/1 2/1/2 # fourth entry is a comment\n",
        OBJ_ATTRIBUTES.replace('\n', " # attribute comment\r\n")
    );
    let mesh = crate::loader::obj::parse_obj(text.as_bytes(), "memory.obj").unwrap();
    assert_eq!(mesh.tris.len(), 1);
    let triangle = &mesh.tris[0];
    for (corner, position, uv) in [
        (0, Vec3::new(0.0, 2.0, 0.0), (1.0, 0.0)),
        (1, Vec3::new(0.0, 0.0, 0.0), (0.0, 1.0)),
        (2, Vec3::new(2.0, 0.0, 0.0), (0.0, 0.0)),
    ] {
        same_position(triangle.p[corner], position);
        close(triangle.p[corner].w, 1.0);
        close(triangle.uv[corner].u, uv.0);
        close(triangle.uv[corner].v, uv.1);
        close(triangle.uv[corner].w, 1.0);
    }
}

#[test]
fn obj_parser_rejects_every_unsupported_face_and_index_class() {
    for (face, message) in [
        ("f", "exactly three"),
        ("f 1/1 2/2", "exactly three"),
        ("f 1/1 2/2 3/3 1/1", "polygons"),
        ("f 1 2/2 3/3", "requires v/vt"),
        ("f 1//1 2/2 3/3", "requires v/vt"),
        ("f /1 2/2 3/3", "requires v/vt"),
        ("f 1/ 2/2 3/3", "requires v/vt"),
        ("f 1/1/ 2/2 3/3", "requires v/vt"),
        ("f 1/1/1/1 2/2 3/3", "requires v/vt"),
        ("f 0/1 2/2 3/3", "position index"),
        ("f -1/1 2/2 3/3", "position index"),
        ("f 4/1 2/2 3/3", "position index"),
        ("f x/1 2/2 3/3", "position index"),
        ("f 1.0/1 2/2 3/3", "position index"),
        ("f 999999999999999999999999/1 2/2 3/3", "position index"),
        ("f 1/0 2/2 3/3", "UV index"),
        ("f 1/-1 2/2 3/3", "UV index"),
        ("f 1/4 2/2 3/3", "UV index"),
        ("f 1/x 2/2 3/3", "UV index"),
        ("f 1/999999999999999999999999 2/2 3/3", "UV index"),
        ("f 1/1/0 2/2 3/3", "normal index"),
        ("f 1/1/-1 2/2 3/3", "normal index"),
        ("f 1/1/x 2/2 3/3", "normal index"),
        ("f 1/1/999999999999999999999999 2/2 3/3", "normal index"),
        ("f 1/1 2/2 3/0", "UV index"),
    ] {
        let error = obj_error(&format!("{OBJ_ATTRIBUTES}{face}\n"));
        assert!(matches!(
            error.kind,
            crate::loader::obj::ObjErrorKind::InvalidRecord(_)
        ));
        assert_eq!(error.line, Some(7), "{face}");
        assert_eq!(error.path, std::path::Path::new("fixture.obj"));
        let diagnostic = error.to_string();
        assert!(diagnostic.contains("fixture.obj:7"), "{diagnostic}");
        assert!(diagnostic.contains(message), "{diagnostic}");
    }
    for text in [
        "f 1/1 2/2 3/3\n",
        "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1/1 2/2 3/3\n",
    ] {
        assert!(matches!(
            obj_error(text).kind,
            crate::loader::obj::ObjErrorKind::InvalidRecord(_)
        ));
    }
}

#[test]
fn obj_parser_rejects_malformed_and_nonfinite_attributes_even_after_valid_faces() {
    for record in [
        "v",
        "v 0 0",
        "v 0 0 0 1",
        "vt",
        "vt 0",
        "vt 0 0 1",
        "v x 0 0",
        "v 0 x 0",
        "v 0 0 x",
        "vt x 0",
        "vt 0 x",
        "v NaN 0 0",
        "v 0 inf 0",
        "v 0 0 -inf",
        "vt NaN 0",
        "vt 0 inf",
        "v 1e999 0 0",
        "vt 0 -1e999",
    ] {
        let error = obj_error(&format!("{OBJ_ATTRIBUTES}f 1/1 2/2 3/3\n{record}\n"));
        assert_eq!(error.line, Some(8), "{record}");
        assert!(matches!(
            error.kind,
            crate::loader::obj::ObjErrorKind::InvalidRecord(_)
        ));
    }
    let error = obj_error(&format!("{OBJ_ATTRIBUTES}f 1/1 2/2 3/3\nf 1/1 2/2 9/3\n"));
    assert_eq!(error.line, Some(8));
    assert!(error.to_string().contains("position index '9'"));
}

#[test]
fn obj_parser_rejects_empty_geometry() {
    for text in ["", " \n# comment\n", "o ignored\n", OBJ_ATTRIBUTES] {
        let error = obj_error(text);
        assert!(matches!(
            error.kind,
            crate::loader::obj::ObjErrorKind::EmptyGeometry
        ));
        assert_eq!(error.line, None);
        assert!(error.to_string().contains("no triangular textured faces"));
    }
}

#[test]
fn obj_loader_reports_missing_files_and_injected_read_failures() {
    use crate::loader::obj::{ObjErrorKind, load_obj, parse_obj};
    use std::io::{self, Read};
    let temp = ReferenceTemp::new();
    let path = temp.0.join("missing.obj");
    let error = load_obj(&path).err().unwrap();
    assert_eq!(error.path, path);
    assert_eq!(error.line, None);
    match &error.kind {
        ObjErrorKind::Io { operation, source } => {
            assert_eq!(*operation, "open");
            assert_eq!(source.kind(), io::ErrorKind::NotFound);
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(std::error::Error::source(&error).is_some());

    struct Unreadable;
    impl Read for Unreadable {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "injected"))
        }
    }
    // Fail immediately and after a complete valid face: neither may succeed.
    for prefix in [String::new(), format!("{OBJ_ATTRIBUTES}f 1/1 2/2 3/3\n")] {
        let line = prefix.lines().count() + 1;
        let reader = io::BufReader::new(io::Cursor::new(prefix).chain(Unreadable));
        let error = parse_obj(reader, "unreadable.obj").err().unwrap();
        assert_eq!(error.line, Some(line));
        assert_eq!(error.path, std::path::Path::new("unreadable.obj"));
        match &error.kind {
            ObjErrorKind::Io { operation, source } => {
                assert_eq!(*operation, "read");
                assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert!(error.to_string().contains("injected"));
        assert!(std::error::Error::source(&error).is_some());
    }
    let error = parse_obj(&b"v \xff\n"[..], "encoding.obj").err().unwrap();
    assert!(matches!(error.kind, ObjErrorKind::Io { .. }));
    assert_eq!(error.line, Some(1));
}

#[test]
fn obj_parser_enforces_byte_limit_without_partial_success() {
    use crate::loader::obj::{MAX_OBJ_BYTES, ObjErrorKind, parse_obj};
    let mut text = format!("{OBJ_ATTRIBUTES}f 1/1 2/2 3/3\n#");
    text.extend(std::iter::repeat_n('x', MAX_OBJ_BYTES - text.len()));
    assert_eq!(text.len(), MAX_OBJ_BYTES);
    assert_eq!(
        parse_obj(text.as_bytes(), "limit.obj").unwrap().tris.len(),
        1
    );
    text.push('x');
    let error = parse_obj(text.as_bytes(), "limit.obj").err().unwrap();
    assert!(matches!(error.kind, ObjErrorKind::InputTooLarge));
    assert_eq!(error.line, Some(8));
}

#[test]
fn texture_decodes_exact_reference_rgba_and_preserves_source_bytes() {
    use crate::loader::texture::{decode_texture, load_texture};
    let path = reference_path("orientation.png");
    let before = std::fs::read(&path).unwrap();
    let expected = image::load_from_memory(&before).unwrap().into_rgba8();
    let texture = load_texture(&path).unwrap();
    assert_eq!(texture.dimensions(), (32, 32));
    assert_eq!(texture.pixels(), expected.as_raw());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    // Guess from bytes, including an unknown or misleading extension.
    for name in ["memory.texture", "misleading.jpg"] {
        let memory = decode_texture(before.as_slice(), name).unwrap();
        assert_eq!(memory.dimensions(), texture.dimensions());
        assert_eq!(memory.pixels(), texture.pixels());
    }
}

#[test]
fn texture_converts_rgb_and_retains_rgba_alpha_without_downsampling() {
    use crate::loader::texture::decode_texture;
    use image::ImageEncoder;
    for (color, source, expected) in [
        (
            image::ExtendedColorType::Rgb8,
            vec![12, 34, 56, 78, 90, 123],
            vec![12, 34, 56, 255, 78, 90, 123, 255],
        ),
        (
            image::ExtendedColorType::Rgba8,
            vec![12, 34, 56, 0, 78, 90, 123, 42],
            vec![12, 34, 56, 0, 78, 90, 123, 42],
        ),
    ] {
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(&source, 2, 1, color)
            .unwrap();
        let texture = decode_texture(bytes.as_slice(), "tiny.png").unwrap();
        assert_eq!(texture.dimensions(), (2, 1));
        assert_eq!(texture.pixels(), &expected);
    }
    // Exceed the experimental 256px edge, but keep this regression tiny.
    let source: Vec<u8> = (0..257).flat_map(|x| [x as u8, 23, 45, 67]).collect();
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&source, 257, 1, image::ExtendedColorType::Rgba8)
        .unwrap();
    let texture = decode_texture(bytes.as_slice(), "wide.png").unwrap();
    assert_eq!(texture.dimensions(), (257, 1));
    assert_eq!(texture.pixels(), &source);
}

#[test]
fn texture_validates_dimensions_and_storage_independently_of_decode() {
    use crate::loader::texture::{Texture, TextureErrorKind, checked_rgba_len};
    for (width, height) in [(0, 1), (1, 0), (0, 0)] {
        let error = Texture::from_rgba8("synthetic", width, height, vec![]).unwrap_err();
        assert!(matches!(error.kind, TextureErrorKind::ZeroDimension));
        assert!(error.to_string().contains("re-export a nonempty image"));
    }
    for len in [0, 3, 5, 8] {
        let error = Texture::from_rgba8("synthetic", 1, 1, vec![0; len]).unwrap_err();
        assert!(matches!(
            error.kind,
            TextureErrorKind::InvalidStorage { expected: 4, actual } if actual == len
        ));
        assert!(error.to_string().contains("width * height * 4"));
    }
    let pixels = vec![1, 2, 3, 4];
    let texture = Texture::from_rgba8("one pixel", 1, 1, pixels.clone()).unwrap();
    assert_eq!(texture.dimensions(), (1, 1));
    assert_eq!(texture.pixels(), &pixels);
    let error = checked_rgba_len("overflow", u32::MAX, u32::MAX).unwrap_err();
    assert!(matches!(error.kind, TextureErrorKind::SizeOverflow));
    assert!(error.to_string().contains("use a smaller image"));
}

#[test]
fn texture_rejects_oversized_dimensions_before_pixel_allocation() {
    use crate::loader::texture::{
        MAX_TEXTURE_DIMENSION, MAX_TEXTURE_RGBA_BYTES, Texture, TextureErrorKind, checked_rgba_len,
        decode_texture,
    };
    assert_eq!(
        checked_rgba_len("limit", MAX_TEXTURE_DIMENSION, MAX_TEXTURE_DIMENSION).unwrap(),
        MAX_TEXTURE_RGBA_BYTES
    );
    for (width, height) in [(4097, 1), (1, 4097), (u32::MAX, 1)] {
        let error = Texture::from_rgba8("too-large", width, height, vec![]).unwrap_err();
        assert!(matches!(error.kind, TextureErrorKind::TooLarge { .. }));
    }
    // Tiny PPM headers advertise huge images, with no pixel payload at all.
    // A Limits error proves rejection precedes reading/allocating pixel output.
    for header in ["P6\n4097 1\n255\n", "P6\n1 4097\n255\n"] {
        let error = decode_texture(header.as_bytes(), "huge.ppm").unwrap_err();
        assert!(matches!(
            error.kind,
            TextureErrorKind::Decode(image::ImageError::Limits(_))
        ));
        assert!(error.to_string().contains("documented texture limits"));
    }
}

#[test]
fn texture_rejects_empty_corrupt_and_truncated_images_with_context() {
    use crate::loader::texture::{TextureErrorKind, decode_texture};
    let reference = std::fs::read(reference_path("orientation.png")).unwrap();
    for bytes in [&b""[..], &b"corrupt image"[..], &reference[..40]] {
        let error = decode_texture(bytes, "broken.png").unwrap_err();
        assert_eq!(error.path, std::path::Path::new("broken.png"));
        assert!(matches!(error.kind, TextureErrorKind::Decode(_)));
        assert!(error.to_string().contains("texture broken.png: decode:"));
        assert!(error.to_string().contains("re-export a valid image"));
        assert!(std::error::Error::source(&error).is_some());
    }
    let error = decode_texture(&b"P6\n0 1\n255\n"[..], "zero.ppm").unwrap_err();
    assert!(matches!(
        error.kind,
        TextureErrorKind::Decode(_) | TextureErrorKind::ZeroDimension
    ));
}

#[test]
fn texture_rejects_native_decode_storage_before_allocating_pixels() {
    use crate::loader::texture::{TextureErrorKind, decode_texture};
    // This tiny header describes 4096² RGB32F pixels (192 MiB), exceeding the
    // 128 MiB native decode budget even though its RGBA8 output would fit.
    let header = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 4096 +X 4096\n";
    let error = decode_texture(&header[..], "native-too-large.hdr").unwrap_err();
    assert!(matches!(
        error.kind,
        TextureErrorKind::Decode(image::ImageError::Limits(_))
    ));
    assert!(error.to_string().contains("re-export a valid image"));
}

#[test]
fn texture_reports_missing_files_and_injected_unreadable_resources() {
    use crate::loader::texture::{TextureErrorKind, decode_texture, load_texture};
    use std::io::{self, Read};
    let temp = ReferenceTemp::new();
    let path = temp.0.join("missing.png");
    let error = load_texture(&path).unwrap_err();
    assert_eq!(error.path, path);
    assert!(matches!(
        error.kind,
        TextureErrorKind::Io { operation: "open", ref source }
            if source.kind() == io::ErrorKind::NotFound
    ));
    assert!(error.to_string().contains("check the path and read access"));
    assert!(std::error::Error::source(&error).is_some());

    struct Unreadable;
    impl Read for Unreadable {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "injected"))
        }
    }
    let bytes = std::fs::read(reference_path("orientation.png")).unwrap();
    for prefix in [vec![], bytes] {
        let error = decode_texture(io::Cursor::new(prefix).chain(Unreadable), "unreadable.png")
            .unwrap_err();
        assert_eq!(error.path, std::path::Path::new("unreadable.png"));
        assert!(matches!(
            error.kind,
            TextureErrorKind::Io { operation: "read", ref source }
                if source.kind() == io::ErrorKind::PermissionDenied
        ));
        assert!(error.to_string().contains("injected"));
        assert!(std::error::Error::source(&error).is_some());
    }
}

#[test]
fn texture_bounds_encoded_reads_and_accepts_exact_input_limit() {
    use crate::loader::texture::{MAX_TEXTURE_INPUT_BYTES, TextureErrorKind, decode_texture};
    use std::io::Read;
    // Trailing data is accepted by the image decoder and counts toward the limit.
    let mut bytes = std::fs::read(reference_path("orientation.png")).unwrap();
    bytes.resize(MAX_TEXTURE_INPUT_BYTES, 0);
    assert_eq!(
        decode_texture(bytes.as_slice(), "limit.png")
            .unwrap()
            .dimensions(),
        (32, 32)
    );
    // An unbounded reader must stop after limit+1, without decoding its prefix.
    let consumed = std::cell::Cell::new(0);
    struct Endless<'a>(&'a std::cell::Cell<usize>);
    impl Read for Endless<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            buffer.fill(0);
            self.0.set(self.0.get() + buffer.len());
            Ok(buffer.len())
        }
    }
    let error = decode_texture(Endless(&consumed), "endless.png").unwrap_err();
    assert!(matches!(
        error.kind,
        TextureErrorKind::TooLarge {
            stage: "encoded input bytes",
            ..
        }
    ));
    assert_eq!(consumed.get(), MAX_TEXTURE_INPUT_BYTES + 1);
    assert!(error.to_string().contains("use a smaller image"));
}

#[test]
fn startup_reference_from_temporary_bundle_renders_the_agreed_pose() {
    let temp = ReferenceTemp::new();
    let assets = temp.0.join("assets/reference");
    std::fs::create_dir_all(&assets).unwrap();
    for name in ["scene.obj", "orientation.png"] {
        std::fs::copy(reference_path(name), assets.join(name)).unwrap();
    }
    let config = crate::app::DemoConfig::reference(&temp.0);
    let mut app = crate::app::App::new(Extent::default(), &config).unwrap();
    // Assets are owned, not lazily read while rendering.
    std::fs::remove_dir_all(&assets).unwrap();
    let mut frame = vec![123; 800 * 600 * 4];
    app.render(&mut frame).unwrap();
    for (x, y, expected) in [
        (300, 230, [220, 50, 50, 255]),
        (500, 230, [50, 200, 80, 255]),
        (300, 320, [50, 90, 220, 255]),
        (500, 320, [240, 200, 40, 255]),
        (0, 0, [0, 0, 0, 255]),
    ] {
        let offset = (y * 800 + x) * 4;
        assert_eq!(&frame[offset..offset + 4], &expected);
    }
    // The block front covers this sample, rather than the wall behind it.
    let offset = (340 * 800 + 400) * 4;
    assert_eq!(&frame[offset..offset + 4], &[220, 50, 50, 255]);
    let first = frame.clone();
    app.render(&mut frame).unwrap();
    assert_eq!(frame, first);
}

#[test]
fn startup_rejects_bad_resources_atomically_with_path_cause_and_remedy() {
    use crate::app::{App, DemoConfig, StartupError};
    use std::error::Error;

    let temp = ReferenceTemp::new();
    let mut config = DemoConfig::reference(&temp.0);
    config.mesh_path = temp.0.join("scene.obj");
    config.texture_path = temp.0.join("texture.png");
    for case in ["missing OBJ", "invalid OBJ", "missing PNG", "corrupt PNG"] {
        if case != "missing OBJ" {
            std::fs::copy(reference_path("scene.obj"), &config.mesh_path).unwrap();
        }
        if case == "invalid OBJ" {
            std::fs::write(&config.mesh_path, b"v invalid 0 0\n").unwrap();
        }
        if case == "corrupt PNG" {
            std::fs::write(&config.texture_path, b"not a PNG").unwrap();
        }
        let error = match App::new(Extent::default(), &config) {
            Ok(_) => panic!("{case} published a usable App"),
            Err(error) => error,
        };
        let path = if case.ends_with("OBJ") {
            assert!(matches!(error, StartupError::Obj(_)));
            &config.mesh_path
        } else {
            assert!(matches!(error, StartupError::Texture(_)));
            &config.texture_path
        };
        let message = error.to_string();
        assert!(message.contains(&path.display().to_string()), "{message}");
        assert!(message.contains("repository root"), "{message}");
        assert!(message.contains("restored from the source bundle"));
        assert!(error.source().is_some());
        assert!(message.contains(match case {
            "missing OBJ" | "missing PNG" => "open",
            "invalid OBJ" => ":1:",
            "corrupt PNG" => "decode",
            _ => unreachable!(),
        }));
    }
    // A corrected second resource permits a fresh, complete construction.
    std::fs::copy(reference_path("orientation.png"), &config.texture_path).unwrap();
    assert!(App::new(Extent::default(), &config).is_ok());
}

#[test]
fn ce007_extent_counts_and_invalid_dimensions() {
    assert_eq!(Extent::default().dimensions(), (800, 600));
    assert_eq!(Extent::new(3, 2).unwrap().pixels(), 6);
    for (w, h, error) in [
        (0, 1, LayoutError::ZeroExtent),
        (1, 0, LayoutError::ZeroExtent),
        (0, 0, LayoutError::ZeroExtent),
        (u32::MAX, u32::MAX, LayoutError::Overflow),
        (1 << 31, 1 << 30, LayoutError::Overflow),
    ] {
        assert_eq!(Extent::new(w, h).unwrap_err(), error);
        assert_eq!(TextureView::new(w, h, &[]).err(), Some(error));
    }
}

#[test]
fn ce007_wrong_lengths_fail_before_mutation() {
    let extent = Extent::new(2, 1).unwrap();
    for (f, d, error) in [
        (7, 2, LayoutError::FrameLength),
        (9, 2, LayoutError::FrameLength),
        (8, 1, LayoutError::DepthLength),
        (8, 3, LayoutError::DepthLength),
    ] {
        let mut frame = [17; 9];
        let mut depth = [1.5; 3];
        assert_eq!(
            RenderTarget::new(extent, &mut frame[..f], &mut depth[..d]).err(),
            Some(error)
        );
        assert_eq!(frame, [17; 9]);
        assert_eq!(depth, [1.5; 3]);
    }
    for len in [7, 9] {
        assert_eq!(
            TextureView::new(2, 1, &[0; 9][..len]).err(),
            Some(LayoutError::TextureLength)
        );
    }
    let mut app = crate::app::App::new(extent, &crate::app::DemoConfig::reference(".")).unwrap();
    let mut frame = [11; 9];
    assert_eq!(app.render(&mut frame), Err(LayoutError::FrameLength));
    assert_eq!(frame, [11; 9]);
}

#[test]
fn ce007_guarded_clear_and_draw() {
    for (w, h) in [(1, 1), (2, 2), (3, 1)] {
        let extent = Extent::new(w, h).unwrap();
        let n = extent.pixels();
        let mut frame = vec![19; 4 * n + 2];
        let mut depth = vec![-2.0; n + 2];
        let texture = [99, 9, 8, 7, 6, 99];
        let mut target =
            RenderTarget::new(extent, &mut frame[1..=4 * n], &mut depth[1..=n]).unwrap();
        target.clear();
        fill_triangle(
            &mut target,
            &screen_triangle(0.25),
            TextureView::new(1, 1, &texture[1..5]).unwrap(),
        );
        assert_eq!((frame[0], frame[4 * n + 1]), (19, 19));
        assert_eq!((depth[0], depth[n + 1]), (-2.0, -2.0));
        assert!(
            frame[1..=4 * n]
                .chunks_exact(4)
                .all(|p| p == [9, 8, 7, 255])
        );
        assert_eq!(depth[1..=n], vec![0.25; n]);
    }
}

#[test]
fn ce007_invalid_attributes_cannot_reserve_depth() {
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -1.0] {
        let mut frame = [17; 4];
        let mut depth = [1.0];
        let mut target =
            RenderTarget::new(Extent::new(1, 1).unwrap(), &mut frame, &mut depth).unwrap();
        let texture = TextureView::new(1, 1, &[255; 4]).unwrap();
        let mut tri = screen_triangle(0.25);
        tri.uv[0].w = invalid;
        fill_triangle(&mut target, &tri, texture);
        if !invalid.is_finite() {
            let mut tri = screen_triangle(0.25);
            tri.uv[1].v = invalid;
            fill_triangle(&mut target, &tri, texture);
            fill_triangle(&mut target, &screen_triangle(invalid), texture);
        }
        assert_eq!(frame, [17; 4]);
        assert_eq!(depth, [1.0]);
    }
}

#[test]
fn ce007_startup_rejects_nonfinite_transforms() {
    use crate::app::{App, DemoConfig, StartupError};
    for case in 0..4 {
        let mut demo = DemoConfig::reference(".");
        match case {
            0 => demo.camera_position.x = f32::INFINITY,
            1 => demo.camera_pitch = f32::NAN,
            2 => demo.camera_yaw = f32::NEG_INFINITY,
            _ => demo.world.set(3, 2, f32::NAN),
        }
        assert!(matches!(
            App::new(Extent::default(), &demo),
            Err(StartupError::NonfiniteTransform)
        ));
    }
}

mod ce013 {
    use super::*;
    use crate::FrameClock;
    use crate::app::{App, DemoConfig};
    use std::time::{Duration, Instant};
    use winit::event::{
        ElementState::{Pressed, Released},
        VirtualKeyCode::{A, D, S, W},
    };

    fn demo() -> App {
        let mut app = App::new(Extent::new(8, 6).unwrap(), &DemoConfig::reference(".")).unwrap();
        app.handle_window_event(&winit::event::WindowEvent::Focused(true));
        app.capture_result(Some(crate::app::CaptureMode::Locked));
        app
    }

    #[test]
    fn elapsed_is_bounded_and_excess_is_discarded() {
        let mut app = demo();
        app.handle_key(W, Pressed, false);
        for (elapsed, z) in [
            (Duration::ZERO, 0.0),
            (Duration::from_millis(20), 0.1),
            (Duration::from_millis(50), 0.35),
            (Duration::from_millis(51), 0.6),
            (Duration::MAX, 0.85),
            (Duration::ZERO, 0.85),
        ] {
            app.update(elapsed);
            same_position(app.camera().position, Vec3::new(0.0, 1.7, z));
        }
    }

    #[test]
    fn independent_keys_cancel_and_release_at_nonzero_pitch() {
        let mut app = demo();
        app.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (0.0, -800.0),
        });
        for key in [W, A, S, D] {
            app.handle_key(key, Pressed, false);
        }
        let step = Duration::from_millis(50);
        app.update(step);
        close(app.camera().pitch, 1.5);
        same_position(app.camera().position, Vec3::new(0.0, 1.7, 0.0));
        for (first, second) in [(S, A), (W, D)] {
            app.handle_key(first, Released, false);
            app.handle_key(second, Released, false);
            app.update(step);
            same_position(app.camera().position, Vec3::new(0.25, 1.7, 0.25));
        }
        app.handle_key(S, Pressed, false);
        app.handle_key(A, Pressed, false);
        app.update(step);
        same_position(app.camera().position, Vec3::new(0.0, 1.7, 0.0));
    }

    #[test]
    fn look_is_consumed_once_before_movement_independently_of_elapsed() {
        let run = |elapsed| {
            let mut app = demo();
            app.handle_key(W, Pressed, false);
            for delta in [(20.0, 40.0), (80.0, 160.0)] {
                app.handle_device_event(&DeviceEvent::MouseMotion { delta });
            }
            app.update(elapsed);
            close(app.camera().yaw, -0.25);
            close(app.camera().pitch, -0.5);
            let position = app.camera().position;
            app.update(Duration::ZERO);
            close(app.camera().yaw, -0.25);
            close(app.camera().pitch, -0.5);
            app.handle_device_event(&DeviceEvent::MouseMotion {
                delta: (0.0, 800.0),
            });
            app.update(Duration::ZERO);
            close(app.camera().pitch, -1.5);
            [position.x, position.y, position.z]
        };
        assert_eq!(run(Duration::ZERO), [0.0, 1.7, 0.0]);
        let step = Duration::from_millis(20);
        let result = run(step);
        assert_eq!(result, run(step));
        close(result[0], 0.1 * 0.25_f32.sin());
        close(result[1], 1.7);
        close(result[2], 0.1 * 0.25_f32.cos());
    }

    #[test]
    fn reset_discards_suspended_time_and_resumes_from_first_sample() {
        let mut clock = FrameClock::default();
        let start = Instant::now();
        let step = Duration::from_millis(16);
        assert_eq!(clock.tick(start), Duration::ZERO);
        assert_eq!(clock.tick(start + step), step);
        clock.reset();
        let resumed = start + Duration::from_secs(60);
        assert_eq!(clock.tick(resumed), Duration::ZERO);
        assert_eq!(clock.tick(resumed + step), step);
    }
}

#[test]
fn ce008_rejects_invalid_or_unrepresentable_projection() {
    for bad in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(Projection::new(bad, 1.0, 0.1, 100.0).is_none());
        assert!(Projection::new(90.0, bad, 0.1, 100.0).is_none());
        assert!(Projection::new(90.0, 1.0, bad, 100.0).is_none());
        assert!(Projection::new(90.0, 1.0, 0.1, bad).is_none());
    }
    for (fov, aspect, near, far) in [
        (180.0, 1.0, 0.1, 100.0),
        (181.0, 1.0, 0.1, 100.0),
        (90.0, 1.0, 2.0, 2.0),
        (90.0, 1.0, 3.0, 2.0),
        (f32::MIN_POSITIVE, 1.0, 0.1, 100.0),
        (45.0, f32::MAX, 0.1, 100.0),
        (90.0, 1.0, 2.0, f32::MAX),
        (90.0, 1.0, 1e-30, 1e-29),
    ] {
        assert!(Projection::new(fov, aspect, near, far).is_none());
    }
    let mut config = crate::app::DemoConfig::reference(".");
    config.near = config.far;
    assert!(matches!(
        crate::app::App::new(Extent::default(), &config),
        Err(crate::app::StartupError::InvalidProjection)
    ));
}

#[test]
fn ce008_depth_and_viewport_use_internal_aspect() {
    for (width, height, x, y) in [(800, 600, 550.0, 150.0), (600, 800, 500.0, 200.0)] {
        let extent = Extent::new(width, height).unwrap();
        let projection = Projection::new(90.0, extent.height_over_width(), 2.0, 32.0).unwrap();
        for (z, depth) in [(2.0, 0.0), (32.0, 1.0)] {
            let clip = Vec3::new(z * 0.5, z * 0.5, z).matrix_multiply_vector(projection.matrix());
            close(clip.w, z);
            close(clip.z / clip.w, depth);
            // The legacy 3.14159 approximation shifts these by < 0.001 pixel.
            assert!(((1.0 + clip.x / clip.w) * width as f32 * 0.5 - x).abs() < 0.001);
            assert!(((1.0 - clip.y / clip.w) * height as f32 * 0.5 - y).abs() < 0.001);
        }
    }
}

#[test]
fn ce008_mesh_clips_crossing_triangle_at_configured_near() {
    let mesh = Mesh {
        tris: vec![Triangle {
            p: [
                Vec3::new(-1.0, -1.0, 2.0),
                Vec3::new(0.0, 1.0, 1.0),
                Vec3::new(1.0, -1.0, 2.0),
            ],
            ..Triangle::default()
        }],
    };
    let extent = Extent::new(16, 16).unwrap();
    for (near, visible_top, visible_base) in
        [(1.0, true, true), (1.5, false, true), (2.5, false, false)]
    {
        let mut frame = [0; 16 * 16 * 4];
        let mut depth = [0.0; 16 * 16];
        let mut target = RenderTarget::new(extent, &mut frame, &mut depth).unwrap();
        target.clear();
        let projection = Projection::new(90.0, extent.height_over_width(), near, 8.0).unwrap();
        render_mesh(
            &mut target,
            &mesh,
            Vec3::default(),
            Vec3::new(0.0, 0.0, 1.0),
            &projection,
            &identity(),
            TextureView::new(1, 1, &[255; 4]).unwrap(),
        );
        // At near=1.5 both intersections lie at y=0 in view space (screen y=8).
        assert_eq!(depth[6 * 16 + 8].is_finite(), visible_top);
        assert_eq!(depth[10 * 16 + 8].is_finite(), visible_base);
        assert!(depth.iter().all(|z| *z >= -1e-5));
        if !visible_base {
            assert!(depth.iter().all(|z| z.is_infinite()));
        }
    }
}

mod ce014 {
    use super::*;
    use crate::app::{
        App, DemoConfig,
        HostAction::{Capture, Exit, None, Release},
    };
    use std::time::Duration;
    use winit::event::{
        ElementState::{Pressed, Released},
        VirtualKeyCode::{A, D, Escape, S, W},
        WindowEvent::{CloseRequested, Focused},
    };

    fn demo() -> App {
        App::new(Extent::new(8, 6).unwrap(), &DemoConfig::reference(".")).unwrap()
    }

    fn motion(app: &mut App) {
        app.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (80.0, -40.0),
        });
    }

    fn unchanged(app: &mut App) {
        app.update(Duration::MAX);
        same_position(app.camera().position, Vec3::new(0.0, 1.7, 0.0));
        close(app.camera().yaw, 0.0);
        close(app.camera().pitch, 0.0);
    }

    #[test]
    fn clearing_motion_and_held_keys_preserves_release_requirements() {
        use crate::input::MovementKey;
        let mut input = InputState::new();
        for key in [W, A, S, D] {
            input.handle_key(key, Pressed, false, true);
        }
        input.handle_device_event(&DeviceEvent::MouseMotion { delta: (1.0, -2.0) });
        input.clear();
        input.handle_key(W, Released, true, false);
        input.handle_key(W, Pressed, false, true);
        assert_eq!(input.take_mouse_delta(), (0.0, 0.0));
        for key in [input.forward, input.backward, input.left, input.right] {
            assert!(key == MovementKey::AwaitRelease);
        }
    }

    #[test]
    fn focus_loss_discards_queued_input_and_requires_recapture() {
        let mut app = demo();
        assert_eq!(app.handle_window_event(&Focused(true)), Capture);
        app.capture_result(Some(crate::app::CaptureMode::Locked));
        app.handle_key(W, Pressed, false);
        motion(&mut app);
        assert_eq!(app.handle_window_event(&Focused(false)), Release);
        assert_eq!(app.left_press(), None);
        motion(&mut app);
        unchanged(&mut app);
        assert_eq!(app.handle_window_event(&Focused(true)), None);
        assert_eq!(app.handle_window_event(&Focused(true)), None);
        motion(&mut app);
        unchanged(&mut app);
        assert_eq!(app.left_press(), Capture);
        motion(&mut app);
        unchanged(&mut app);
        app.capture_result(Some(crate::app::CaptureMode::Locked));
        unchanged(&mut app);
        motion(&mut app);
        app.update(Duration::ZERO);
        close(app.camera().yaw, -0.2);
        close(app.camera().pitch, 0.1);
    }

    #[test]
    fn each_held_key_needs_a_real_release_then_fresh_press() {
        for (key, x, z) in [
            (W, 0.0, 0.25),
            (S, 0.0, -0.25),
            (A, -0.25, 0.0),
            (D, 0.25, 0.0),
        ] {
            let mut app = demo();
            assert_eq!(app.handle_window_event(&Focused(true)), Capture);
            app.capture_result(Some(crate::app::CaptureMode::Locked));
            app.handle_key(key, Pressed, false);
            app.handle_window_event(&Focused(false));
            app.handle_key(key, Released, true);
            app.handle_window_event(&Focused(true));
            app.handle_key(key, Pressed, true);
            assert_eq!(app.left_press(), Capture);
            app.capture_result(Some(crate::app::CaptureMode::Locked));
            unchanged(&mut app);
            for _ in 0..2 {
                app.handle_key(key, Pressed, false);
                unchanged(&mut app);
            }
            app.handle_key(key, Released, false);
            app.handle_key(key, Pressed, false);
            app.update(Duration::MAX);
            same_position(app.camera().position, Vec3::new(x, 1.7, z));
        }
    }

    #[test]
    fn inactive_and_synthetic_presses_block_repeats_until_release() {
        let mut app = demo();
        assert_eq!(app.handle_window_event(&Focused(true)), Capture);
        app.capture_result(Option::None);
        app.handle_key(W, Pressed, false);
        app.handle_key(A, Pressed, false);
        app.handle_key(A, Released, false);
        assert_eq!(app.left_press(), Capture);
        app.capture_result(Some(crate::app::CaptureMode::Locked));
        app.handle_key(D, Pressed, true);
        app.handle_key(D, Pressed, false);
        app.handle_key(W, Pressed, false);
        unchanged(&mut app);
        app.handle_key(A, Pressed, false);
        app.update(Duration::MAX);
        same_position(app.camera().position, Vec3::new(-0.25, 1.7, 0.0));
    }

    #[test]
    fn focus_loss_invalidates_pending_capture_and_exit_stays_available() {
        let mut app = demo();
        assert_eq!(app.handle_window_event(&Focused(true)), Capture);
        assert_eq!(app.handle_window_event(&Focused(false)), Release);
        app.capture_result(Some(crate::app::CaptureMode::Locked));
        motion(&mut app);
        app.handle_key(W, Pressed, false);
        unchanged(&mut app);
        assert_eq!(app.handle_key(Escape, Pressed, false), Exit);
        assert_eq!(app.handle_window_event(&CloseRequested), Exit);
    }
}

mod ce009 {
    use super::*;
    use crate::app::DemoConfig;
    use crate::math::mat4::{Mat4x4, rotation_x, rotation_z};
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn ce009_axes_and_row_vector_composition_distinguish_points_from_directions() {
        let x = Vec3::direction(1.0, 0.0, 0.0);
        let y = Vec3::direction(0.0, 1.0, 0.0);
        let z = Vec3::direction(0.0, 0.0, 1.0);
        same_position(y.matrix_multiply_vector(&rotation_x(FRAC_PI_2)), z);
        same_position(x.matrix_multiply_vector(&rotation_z(FRAC_PI_2)), y);
        let world = DemoConfig::legacy_world(FRAC_PI_2);
        // X rotation takes +Y to +Z before the Z rotation, which leaves it fixed.
        same_position(y.matrix_multiply_vector(&world), z);
        let point = Vec3::point(0.0, 1.0, 0.0);
        same_position(
            point.matrix_multiply_vector(&world),
            Vec3::point(0.0, 0.0, 17.0),
        );
        close((point - Vec3::point(1.0, 2.0, 3.0)).w, 1.0);
        close((y + point).w, 0.0);
    }

    fn triangle(z: f32) -> Mesh {
        Mesh {
            tris: vec![Triangle {
                p: [
                    Vec3::point(-4.0, -4.0, z),
                    Vec3::point(0.0, 4.0, z),
                    Vec3::point(4.0, -4.0, z),
                ],
                ..Triangle::default()
            }],
        }
    }

    fn draw(draws: &[(&Mesh, &Mat4x4, [u8; 4])]) -> (Vec<u8>, Vec<f32>) {
        let extent = Extent::new(32, 32).unwrap();
        let mut frame = vec![99; extent.pixels() * 4];
        let mut depth = vec![0.0; extent.pixels()];
        let mut target = RenderTarget::new(extent, &mut frame, &mut depth).unwrap();
        let projection = Projection::new(90.0, extent.height_over_width(), 1.0, 32.0).unwrap();
        target.clear();
        for (mesh, world, rgba) in draws {
            render_mesh(
                &mut target,
                mesh,
                Vec3::default(),
                Vec3::direction(0.0, 0.0, 1.0),
                &projection,
                world,
                TextureView::new(1, 1, rgba).unwrap(),
            );
        }
        (frame, depth)
    }

    #[test]
    fn ce009_explicit_demo_matches_independently_placed_geometry() {
        let theta = 0.63_f32;
        let mut placed = triangle(0.0);
        // Expand the old X then Z rotation by hand for points on local z=0.
        let (sx, cx) = theta.sin_cos();
        let (sz, cz) = (theta * 0.5).sin_cos();
        for p in &mut placed.tris[0].p {
            *p = Vec3::point(
                p.x * cz - p.y * cx * sz,
                p.x * sz + p.y * cx * cz,
                16.0 + p.y * sx,
            );
        }
        let (expected, depth) = draw(&[(&placed, &identity(), [255; 4])]);
        let (actual, explicit_depth) =
            draw(&[(&triangle(0.0), &DemoConfig::legacy_world(theta), [255; 4])]);
        assert!(depth.iter().any(|z| z.is_finite()));
        assert_eq!(actual, expected);
        for (a, b) in explicit_depth.into_iter().zip(depth) {
            if b.is_infinite() {
                assert_eq!(a, b);
            } else {
                close(a, b);
            }
        }
    }

    #[test]
    fn ce009_identity_world_preserves_depth_across_mesh_draws() {
        let near = triangle(4.0);
        let far = triangle(8.0);
        let world = identity();
        let red = (&near, &world, [255, 0, 0, 255]);
        let blue = (&far, &world, [0, 0, 255, 255]);
        let center = 16 * 32 + 16;
        for draws in [[red, blue], [blue, red]] {
            let (frame, depth) = draw(&draws);
            assert_eq!(&frame[center * 4..center * 4 + 4], &red.2);
            // For near=1, far=32, projected depth at view z=4 is 24/31.
            close(depth[center], 24.0 / 31.0);
        }
    }
}

mod ce015 {
    use super::*;
    use crate::app::{App, CaptureMode, DemoConfig, HostAction};
    use crate::{Cursor, FrameClock, apply_action, capture};
    use std::cell::RefCell;
    use std::time::{Duration, Instant};
    use winit::event::{ElementState::Pressed, VirtualKeyCode::W, WindowEvent::Focused};
    use winit::event_loop::ControlFlow;
    use winit::window::CursorGrabMode;

    #[derive(Default)]
    pub(super) struct Fake {
        pub(super) log: RefCell<Vec<&'static str>>,
        motion_error: Option<&'static str>,
        failures: Vec<CursorGrabMode>,
    }

    impl Cursor for Fake {
        fn drawable(&self) -> bool {
            true
        }

        fn check_motion(&self) -> Result<(), String> {
            self.log.borrow_mut().push("motion");
            self.motion_error.map_or(Ok(()), |cause| Err(cause.into()))
        }

        fn grab(&self, mode: CursorGrabMode) -> Result<(), String> {
            self.log.borrow_mut().push(match mode {
                CursorGrabMode::Locked => "lock",
                CursorGrabMode::Confined => "confine",
                CursorGrabMode::None => "release",
            });
            if self.failures.contains(&mode) {
                Err(format!("reported {mode:?} error"))
            } else {
                Ok(())
            }
        }

        fn visible(&self, visible: bool) {
            self.log
                .borrow_mut()
                .push(if visible { "show" } else { "hide" });
        }
    }

    fn demo() -> App {
        App::new(Extent::new(8, 6).unwrap(), &DemoConfig::reference(".")).unwrap()
    }

    fn focus(app: &mut App, cursor: &Fake, focused: bool) -> Option<ControlFlow> {
        let action = app.handle_window_event(&Focused(focused));
        apply_action(cursor, app, &mut FrameClock::default(), action)
    }

    fn inactive(app: &mut App) {
        assert_eq!(app.capture_mode(), None);
        app.handle_key(W, Pressed, false);
        app.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (100.0, 50.0),
        });
        app.update(Duration::MAX);
        same_position(app.camera().position, Vec3::new(0.0, 1.7, 0.0));
        close(app.camera().yaw, 0.0);
        close(app.camera().pitch, 0.0);
    }

    #[test]
    fn fallback_uses_relative_motion_and_releases_before_explicit_recapture() {
        let mut app = demo();
        let cursor = Fake {
            failures: vec![CursorGrabMode::Locked],
            ..Fake::default()
        };
        assert_eq!(focus(&mut app, &cursor, true), None);
        assert_eq!(app.capture_mode(), Some(CaptureMode::Confined));
        assert_eq!(cursor.log.take(), ["motion", "lock", "confine", "hide"]);
        app.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (100.0, 0.0),
        });
        app.update(Duration::ZERO);
        close(app.camera().yaw, -0.25);
        app.handle_key(W, Pressed, false);
        app.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (100.0, 0.0),
        });
        assert_eq!(focus(&mut app, &cursor, false), None);
        assert_eq!(focus(&mut app, &cursor, true), None);
        assert_eq!(cursor.log.take(), ["release", "show"]);
        let action = app.left_press();
        let mut clock = FrameClock::default();
        let now = Instant::now();
        clock.tick(now);
        assert_eq!(apply_action(&cursor, &mut app, &mut clock, action), None);
        assert_eq!(clock.tick(now + Duration::from_secs(1)), Duration::ZERO);
        assert_eq!(app.capture_mode(), Some(CaptureMode::Confined));
        app.update(Duration::MAX);
        close(app.camera().yaw, -0.25);
        same_position(app.camera().position, Vec3::new(0.0, 1.7, 0.0));
    }

    #[test]
    fn both_errors_are_retained_and_only_click_retries() {
        let mut app = demo();
        let mut cursor = Fake {
            failures: vec![CursorGrabMode::Locked, CursorGrabMode::Confined],
            ..Fake::default()
        };
        assert_eq!(focus(&mut app, &cursor, true), None);
        inactive(&mut app);
        assert_eq!(focus(&mut app, &cursor, true), None);
        assert_eq!(cursor.log.take(), ["motion", "lock", "confine", "show"]);
        let error = capture(&cursor).unwrap_err();
        assert!(
            error.contains("reported Locked error") && error.contains("reported Confined error")
        );
        cursor.log.take();
        cursor.failures.clear();
        let action = app.left_press();
        assert_eq!(
            apply_action(&cursor, &mut app, &mut FrameClock::default(), action),
            None
        );
        assert_eq!(cursor.log.take(), ["motion", "lock", "hide"]);
        assert_eq!(app.capture_mode(), Some(CaptureMode::Locked));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pointer_constraints_do_not_imply_relative_motion() {
        use crate::relative_motion::has_relative_pointer;

        let mut globals = vec![(1, "zwp_pointer_constraints_v1".to_string(), 1)];
        assert!(!has_relative_pointer(&globals));
        globals.push((2, "zwp_relative_pointer_manager_v1".to_string(), 0));
        assert!(!has_relative_pointer(&globals));
        globals[1].2 = 1;
        assert!(has_relative_pointer(&globals));
    }

    #[test]
    fn absent_motion_and_probe_failure_do_not_grab_or_hide() {
        for cause in ["missing protocol", "registry query failed"] {
            let mut app = demo();
            let cursor = Fake {
                motion_error: Some(cause),
                ..Fake::default()
            };
            assert_eq!(focus(&mut app, &cursor, true), None);
            inactive(&mut app);
            assert_eq!(cursor.log.take(), ["motion", "show"]);
        }
    }

    #[test]
    fn release_failure_shows_pointer_and_exits_unsuccessfully_except_on_explicit_exit() {
        let mut app = demo();
        let cursor = Fake {
            failures: vec![CursorGrabMode::None],
            ..Fake::default()
        };
        assert_eq!(focus(&mut app, &cursor, true), None);
        assert_eq!(
            focus(&mut app, &cursor, false),
            Some(ControlFlow::ExitWithCode(1))
        );
        assert_eq!(
            cursor.log.take(),
            ["motion", "lock", "hide", "release", "show"]
        );
        inactive(&mut app);
        let action = app.handle_window_event(&winit::event::WindowEvent::CloseRequested);
        assert_eq!(
            apply_action(&cursor, &mut app, &mut FrameClock::default(), action),
            Some(ControlFlow::Exit)
        );
        assert_eq!(cursor.log.take(), ["release", "show"]);
    }

    #[test]
    fn cancelled_capture_cannot_activate_or_hide() {
        let mut app = demo();
        let cursor = Fake::default();
        let action = app.handle_window_event(&Focused(true));
        assert_eq!(action, HostAction::Capture);
        assert_eq!(focus(&mut app, &cursor, false), None);
        cursor.log.take();
        assert_eq!(
            apply_action(&cursor, &mut app, &mut FrameClock::default(), action),
            None
        );
        assert!(cursor.log.take().is_empty());
        assert!(!app.capture_result(Some(CaptureMode::Locked)));
        inactive(&mut app);
    }
}

mod ce010 {
    use super::*;

    const COLOR: [u8; 4] = [78, 123, 210, 255];

    // Approximate NDC coordinates at 90 degrees. The world transform places
    // these local vertices at z=2, so the full projection and clip path runs.
    fn guarded_draw(width: u32, height: u32, vertices: [(f32, f32); 3]) -> Vec<bool> {
        let extent = Extent::new(width, height).unwrap();
        let aspect = extent.height_over_width();
        let mesh = Mesh {
            tris: vec![Triangle {
                p: vertices.map(|(x, y)| Vec3::point(2.0 * x / aspect, 2.0 * y, 0.0)),
                ..Triangle::default()
            }],
        };
        let n = extent.pixels();
        let mut frame = vec![41; n * 4 + 8];
        let mut depth = vec![-13.0; n + 2];
        let mut target =
            RenderTarget::new(extent, &mut frame[4..4 + n * 4], &mut depth[1..=n]).unwrap();
        target.clear();
        render_mesh(
            &mut target,
            &mesh,
            Vec3::default(),
            Vec3::direction(0.0, 0.0, 1.0),
            &Projection::new(90.0, aspect, 1.0, 4.0).unwrap(),
            &translation(0.0, 0.0, 2.0),
            TextureView::new(1, 1, &COLOR).unwrap(),
        );
        assert_eq!(&frame[..4], &[41; 4]);
        assert_eq!(&frame[4 + n * 4..], &[41; 4]);
        assert_eq!((depth[0], depth[n + 1]), (-13.0, -13.0));
        frame[4..4 + n * 4]
            .chunks_exact(4)
            .zip(&depth[1..=n])
            .map(|(pixel, &z)| {
                if pixel == COLOR {
                    close(z, 2.0 / 3.0);
                    true
                } else {
                    assert_eq!(pixel, [0, 0, 0, 255]);
                    assert_eq!(z, f32::INFINITY);
                    false
                }
            })
            .collect()
    }

    #[test]
    fn ce010_covering_triangle_reaches_every_last_row_and_column_sample() {
        for (w, h) in [(7, 5), (1, 1), (1, 4), (3, 1), (2, 2)] {
            let pixels = guarded_draw(w, h, [(-5.0, -3.0), (0.0, 4.0), (5.0, -3.0)]);
            assert!(pixels.iter().all(|&p| p), "{w}x{h} coverage: {pixels:?}");
        }
    }

    #[test]
    fn ce010_each_edge_crossing_reaches_only_its_own_boundary() {
        let mut vertices = [(2.0, 0.0), (0.0, -0.75), (0.0, 0.75)];
        let samples = [(7, 4), (4, 0), (0, 4), (4, 7)];
        for expected in samples {
            let pixels = guarded_draw(8, 8, vertices);
            for (x, y) in samples {
                assert_eq!(
                    pixels[8 * y + x],
                    (x, y) == expected,
                    "crossing {expected:?} at ({x},{y})"
                );
            }
            vertices = vertices.map(|(x, y)| (-y, x));
        }
    }

    #[test]
    fn ce010_degenerate_edge_crossing_leaves_small_target_clear() {
        let pixels = guarded_draw(2, 3, [(-2.0, 0.0), (0.0, 0.0), (2.0, 0.0)]);
        assert!(pixels.iter().all(|&p| !p));
    }
}

mod ce011 {
    use super::*;
    use crate::renderer::clipping::clip_view;

    fn projection() -> Projection {
        Projection::new(90.0, 1.0, 2.0, 4.0).unwrap()
    }

    // Project to approximately (2,14), (8,2), (14,14) for every depth set.
    fn triangle([a, b, c]: [f32; 3]) -> Triangle {
        Triangle {
            p: [
                Vec3::point(-0.75 * a, -0.75 * a, a),
                Vec3::point(0.0, 0.75 * b, b),
                Vec3::point(0.75 * c, -0.75 * c, c),
            ],
            uv: [
                Vec2 {
                    u: 0.0,
                    v: 0.0,
                    w: 1.0,
                },
                Vec2 {
                    u: 0.0,
                    v: 1.0,
                    w: 1.0,
                },
                Vec2 {
                    u: 1.0,
                    v: 0.0,
                    w: 1.0,
                },
            ],
            c: 0.75,
            avg_z: 3.25,
        }
    }

    fn normal(tri: &Triangle) -> Vec3 {
        (tri.p[1] - tri.p[0]).cross(tri.p[2] - tri.p[0])
    }

    #[test]
    fn ce011_view_splits_preserve_winding_area_and_source_attributes() {
        // For [1,3,6] the discarded corner fractions are 1/2 * 1/5 at
        // near and 2/5 * 2/3 at far, leaving 19/30 of the original area.
        for (depths, counts, fraction) in [
            ([3.0, 3.0, 3.0], 1..=1, 1.0),
            ([4.0, 4.0, 4.0], 1..=1, 1.0),
            ([6.0, 6.0, 6.0], 0..=0, 0.0),
            ([3.0, 5.0, 5.0], 1..=1, 0.25),
            ([3.0, 3.0, 5.0], 2..=2, 0.75),
            ([1.0, 3.0, 3.0], 2..=2, 0.75),
            ([1.0, 1.0, 3.0], 1..=1, 0.25),
            ([1.0, 3.0, 6.0], 3..=4, 19.0 / 30.0),
        ] {
            let mut source = triangle(depths);
            let [a, b, c] = source.p;
            for order in 0..6 {
                if order == 3 {
                    source.p.swap(1, 2);
                    source.uv.swap(1, 2);
                }
                let n = normal(&source);
                let outputs: Vec<_> = clip_view(&source, &projection()).collect();
                // A different diagonal can subdivide the two-plane case differently.
                assert!(counts.contains(&outputs.len()));
                let mut area = 0.0;
                for out in outputs {
                    let signed = normal(&out).dot(n) / n.dot(n);
                    assert!(signed > 0.0);
                    area += signed;
                    close(out.c, 0.75);
                    close(out.avg_z, 3.25);
                    for (p, uv) in out.p.into_iter().zip(out.uv) {
                        assert!((2.0 - 1e-5..=4.0 + 1e-5).contains(&p.z));
                        close(uv.w, 1.0);
                        // UVs are the original C and B weights in view space.
                        same_position(p, a + (b - a) * uv.v + (c - a) * uv.u);
                    }
                }
                close(area, fraction);
                source.p.rotate_left(1);
                source.uv.rotate_left(1);
            }
        }
    }

    fn draw(depths: [f32; 3]) -> (Vec<u8>, Vec<f32>) {
        let mut frame = vec![99; 16 * 16 * 4];
        let mut depth = vec![0.0; 16 * 16];
        let mut target =
            RenderTarget::new(Extent::new(16, 16).unwrap(), &mut frame, &mut depth).unwrap();
        target.clear();
        let texels: Vec<u8> = (0..25).flat_map(|i| [i % 5, i / 5, 127, 255]).collect();
        render_mesh(
            &mut target,
            &Mesh {
                tris: vec![triangle(depths)],
            },
            Vec3::default(),
            Vec3::direction(0.0, 0.0, 1.0),
            &projection(),
            &identity(),
            TextureView::new(5, 5, &texels).unwrap(),
        );
        (frame, depth)
    }

    #[test]
    fn ce011_inclusive_planes_and_boundary_only_contacts() {
        for (z, expected) in [(2.0, 0.0), (3.0, 2.0 / 3.0), (4.0, 1.0)] {
            let (_, depth) = draw([z; 3]);
            close(depth[8 * 16 + 8], expected);
        }
        for depths in [
            [1.0; 3],
            [5.0; 3],
            [4.0, 5.0, 5.0],
            [4.0, 4.0, 5.0],
            [2.0, 1.0, 1.0],
            [2.0, 2.0, 1.0],
        ] {
            let (frame, depth) = draw(depths);
            assert!(frame.chunks_exact(4).all(|p| p == [0, 0, 0, 255]));
            assert!(depth.iter().all(|&z| z == f32::INFINITY));
        }
    }

    #[test]
    fn ce011_both_plane_crossing_samples_nonuniform_texture() {
        let (frame, depth) = draw([1.0, 3.0, 6.0]);
        // Solve barycentrics on the original projected triangle, independently
        // of its clipping diagonal. Samples avoid texel and clip boundaries.
        for (x, y) in [(7, 5), (10, 9), (9, 11), (12, 13), (3, 13), (13, 13)] {
            let b = (14.0 - (y as f32 + 0.5)) / 12.0;
            let c = (x as f32 + 0.5 - 2.0 - 6.0 * b) / 12.0;
            let a = 1.0 - b - c;
            let inv_z = a + b / 3.0 + c / 6.0;
            let index = y * 16 + x;
            let pixel = &frame[4 * index..4 * index + 4];
            if (0.25..=0.5).contains(&inv_z) {
                let col = (4.0 * c / 6.0 / inv_z) as u8;
                let row = (4.0 * b / 3.0 / inv_z) as u8;
                assert_eq!(pixel, [col, row, 127, 255]);
                close(depth[index], 2.0 - 4.0 * inv_z);
            } else {
                assert_eq!(pixel, [0, 0, 0, 255]);
                assert_eq!(depth[index], f32::INFINITY);
            }
        }
    }
}

mod ce016 {
    use super::*;
    use crate::app::{App, CaptureMode, DemoConfig, HostAction};
    use crate::presentation::{
        Change::{Configure, Keep, Pause},
        Size, SurfaceState, fit,
    };
    use std::time::Duration;
    use winit::event::{ElementState::Pressed, Event, StartCause, VirtualKeyCode::W, WindowEvent};

    #[test]
    fn centered_fit_handles_bars_fractional_downscaling_and_one_pixel_axes() {
        let extent = Extent::default();
        for (w, h, viewport) in [
            (800, 600, [0, 0, 800, 600]),
            (1000, 600, [100, 0, 800, 600]),
            (400, 300, [0, 0, 400, 300]),
            (400, 501, [0, 100, 400, 300]),
            (333, 301, [0, 25, 333, 250]),
            (1334, 900, [67, 0, 1200, 900]),
            (1, 1, [0, 0, 1, 1]),
            (1, 6, [0, 2, 1, 1]),
        ] {
            assert_eq!(fit(extent, Size::new(w, h)), viewport);
        }
        assert_eq!(
            fit(Extent::new(16, 9).unwrap(), Size::new(800, 600)),
            [0, 75, 800, 450]
        );
    }

    #[test]
    fn dpi_uses_recommended_physical_pixels_once_and_rapid_resizes_keep_internal_frame() {
        let mut surface = SurfaceState::default();
        let mut physical = Size::new(1200, 900);
        assert_eq!(
            surface.event(&Event::NewEvents(StartCause::Init), || physical, || None),
            Configure(physical)
        );
        let mut recommended = Size::new(1600, 1200);
        assert_eq!(
            surface.window_event(
                &WindowEvent::ScaleFactorChanged {
                    scale_factor: 2.0,
                    new_inner_size: &mut recommended
                },
                || None
            ),
            Configure(recommended)
        );
        assert_eq!(
            surface.window_event(&WindowEvent::Resized(recommended), || None),
            Keep
        );
        let extent = Extent::new(80, 60).unwrap();
        let mut app = App::new(extent, &DemoConfig::reference(".")).unwrap();
        let mut frame = vec![0; extent.pixels() * 4];
        app.render(&mut frame).unwrap();
        let reference = frame.clone();
        for (w, h) in [(1024, 768), (320, 700), (1, 1), (801, 600)] {
            physical = Size::new(w, h);
            assert_eq!(
                surface.window_event(&WindowEvent::Resized(physical), || None),
                Configure(physical)
            );
            app.render(&mut frame).unwrap();
            assert_eq!(frame, reference);
        }
    }

    #[test]
    fn zero_start_and_suspension_suppress_work_until_actual_restore() {
        let mut surface = SurfaceState::default();
        let size = Size::new(640, 480);
        assert_eq!(
            surface.event(
                &Event::NewEvents(StartCause::Init),
                || Size::new(0, 100),
                || None
            ),
            Pause
        );
        assert!(!surface.drawable());
        assert_eq!(
            surface.window_event(&WindowEvent::Resized(Size::new(100, 0)), || None),
            Keep
        );
        assert_eq!(
            surface.window_event(&WindowEvent::Resized(size), || None),
            Configure(size)
        );
        assert!(surface.drawable());
        assert_eq!(surface.event(&Event::Suspended, || size, || None), Pause);
        assert_eq!(
            surface.window_event(&WindowEvent::Resized(size), || None),
            Keep
        );
        assert_eq!(
            surface.event(&Event::MainEventsCleared, || size, || Some(false)),
            Keep
        );
        assert!(!surface.drawable());
        assert_eq!(
            surface.event(&Event::Resumed, || size, || None),
            Configure(size)
        );
        assert!(surface.drawable());
        assert_eq!(
            surface.window_event(&WindowEvent::Resized(Size::new(0, 0)), || None),
            Pause
        );
        assert!(!surface.drawable());
        assert_eq!(
            surface.window_event(&WindowEvent::Resized(size), || None),
            Configure(size)
        );
    }

    #[test]
    fn reported_minimize_requires_fresh_capture_without_stale_motion() {
        let mut surface = SurfaceState::default();
        let size = Size::new(800, 600);
        assert_eq!(
            surface.event(&Event::NewEvents(StartCause::Init), || size, || Some(false)),
            Configure(size)
        );
        let mut app = App::new(Extent::default(), &DemoConfig::reference(".")).unwrap();
        app.handle_window_event(&WindowEvent::Focused(true));
        app.capture_result(Some(CaptureMode::Locked));
        app.handle_key(W, Pressed, false);
        app.handle_device_event(&DeviceEvent::MouseMotion {
            delta: (100.0, 100.0),
        });
        assert_eq!(
            surface.event(&Event::MainEventsCleared, || size, || Some(true)),
            Pause
        );
        assert_eq!(app.suspend_navigation(), HostAction::Release);
        assert!(!surface.drawable());
        assert_eq!(
            surface.event(&Event::MainEventsCleared, || size, || Some(false)),
            Configure(size)
        );
        assert_eq!(app.capture_mode(), None);
        assert_eq!(app.left_press(), HostAction::Capture);
        app.capture_result(Some(CaptureMode::Locked));
        app.update(Duration::MAX);
        same_position(app.camera().position, Vec3::new(0.0, 1.7, 0.0));
        close(app.camera().yaw, 0.0);
        close(app.camera().pitch, 0.0);
    }
}

mod ce011_numeric {
    use super::*;
    use crate::renderer::clipping::clip_view;

    fn triangle(z: f32, y: f32) -> Triangle {
        let mut tri = Triangle {
            p: [
                Vec3::point(0.0, 0.0, z),
                Vec3::point(0.05, y, 0.0),
                Vec3::point(-0.05, y, 0.0),
            ],
            ..Triangle::default()
        };
        tri.uv[0].u = 1.0;
        tri.uv[1].v = 1.0;
        tri
    }

    fn draw(z: f32, y: f32) -> Vec<f32> {
        let mut frame = vec![0; 128 * 128 * 4];
        let mut depth = vec![0.0; 128 * 128];
        let mut target =
            RenderTarget::new(Extent::new(128, 128).unwrap(), &mut frame, &mut depth).unwrap();
        target.clear();
        render_mesh(
            &mut target,
            &Mesh {
                tris: vec![triangle(z, y)],
            },
            Vec3::default(),
            Vec3::direction(0.0, 0.0, 1.0),
            &Projection::new(90.0, 1.0, 0.1, 1000.0).unwrap(),
            &identity(),
            TextureView::new(1, 1, &[255; 4]).unwrap(),
        );
        depth
    }

    #[test]
    fn ce011_numeric_near_edge_does_not_cover_next_pixel_center() {
        for z in [1200.0, 50.0] {
            // Near-edge y is 64 + 31.5 * (1 - 0.1/z) to within 0.0001 pixel.
            let depth = draw(z, -0.04921875);
            assert!(depth[94 * 128 + 64].is_finite());
            let sample = depth[95 * 128 + 64];
            assert_eq!(sample, f32::INFINITY, "apex {z}");
        }
    }

    #[test]
    fn ce011_numeric_distant_apex_retains_visible_region() {
        let depth = draw(4194304.0, -0.05);
        assert!((0.0..=1.0).contains(&depth[80 * 128 + 64]));
    }

    #[test]
    fn ce011_numeric_intersections_keep_exact_depth_and_small_uv_weight() {
        let projection = Projection::new(90.0, 1.0, 0.1, 1000.0).unwrap();
        for z in [4194304.0, 1200.0] {
            let parts: Vec<_> = clip_view(&triangle(z, -0.05), &projection).collect();
            assert_eq!(parts.len(), 2);
            for part in parts {
                for (p, uv) in part.p.into_iter().zip(part.uv) {
                    assert!(
                        p.z == 0.1 || p.z == 1000.0,
                        "apex {z}, intersection {}",
                        p.z
                    );
                    // The apex alone contributes u, so its weight is exactly z_view / z_apex.
                    let expected = p.z / z;
                    assert!((uv.u - expected).abs() <= expected * 2.0 * f32::EPSILON);
                    close(uv.v, if p.x > 0.0 { 1.0 - expected } else { 0.0 });
                    assert_eq!(uv.w, 1.0);
                }
            }
        }
    }
}

mod ce017 {
    use super::*;
    use crate::app::{App, CaptureMode, DemoConfig, HostAction};
    use crate::presentation::{Size, SurfaceState};
    use crate::recovery::{Failure, Recovery, checked, native};
    use crate::{Cursor, display_exit};
    use pixels::wgpu::SurfaceError::{Lost, OutOfMemory, Outdated, Timeout};
    use std::cell::Cell;
    use std::time::{Duration, Instant};
    use winit::event::{ElementState::Pressed, VirtualKeyCode::Escape, WindowEvent};
    use winit::event_loop::ControlFlow::{ExitWithCode, Poll, Wait, WaitUntil};
    use winit::window::CursorGrabMode;

    fn demo() -> App {
        App::new(Extent::new(8, 6).unwrap(), &DemoConfig::reference(".")).unwrap()
    }

    fn no_resize() -> Result<(), Failure> {
        panic!("unexpected reconfiguration")
    }

    #[test]
    fn retry_waits_sixteen_ms_keeps_count_across_pause_and_exits_on_third_failure() {
        let mut recovery = Recovery::default();
        let start = Instant::now();
        let step = Duration::from_millis(16);
        let warning = recovery
            .finish(Err(Timeout.into()), start, no_resize)
            .unwrap()
            .unwrap();
        assert!(warning.contains("timeout"));
        assert_eq!(
            recovery.flow(true, start + step - Duration::from_nanos(1)),
            WaitUntil(start + step)
        );
        assert_eq!(recovery.flow(false, start + step), Wait);
        assert_eq!(recovery.flow(true, start + step), Poll);
        let mut calls = 0;
        assert!(
            recovery
                .finish(Err(Lost.into()), start + step, || {
                    calls += 1;
                    Ok(())
                })
                .unwrap()
                .is_none()
        );
        assert_eq!(calls, 1);
        assert_eq!(
            recovery.flow(true, start + step),
            WaitUntil(start + step * 2)
        );
        let failure = recovery
            .finish(Err(Outdated.into()), start + step * 2, no_resize)
            .unwrap_err();
        assert!(failure.operation.contains("three consecutive"));
        assert!(failure.cause.contains("changed"));
    }

    #[test]
    fn success_resets_failure_streak_and_warnings_stay_rate_limited() {
        let mut recovery = Recovery::default();
        let start = Instant::now();
        for ms in [0, 16, 32, 48, 1000] {
            let at = start + Duration::from_millis(ms);
            let report = recovery.finish(Err(Timeout.into()), at, no_resize).unwrap();
            assert_eq!(report.is_some(), ms == 0 || ms == 1000);
            if ms == 16 || ms == 48 {
                recovery
                    .finish(Ok(()), at + Duration::from_millis(16), no_resize)
                    .unwrap();
                assert_eq!(recovery.flow(true, at + Duration::from_millis(16)), Poll);
            }
        }
    }

    #[test]
    fn lost_or_outdated_uses_latest_drawable_size_once_and_pauses_at_zero() {
        let mut recovery = Recovery::default();
        let mut surface = SurfaceState::default();
        let mut seen = vec![];
        let start = Instant::now();
        for (i, (error, size)) in [(Outdated, Size::new(901, 700)), (Lost, Size::new(0, 700))]
            .into_iter()
            .enumerate()
        {
            recovery
                .finish(
                    Err(error.into()),
                    start + Duration::from_millis(i as u64 * 16),
                    || {
                        if let Some(latest) = surface.recovery_size(size, false) {
                            seen.push(latest);
                        }
                        Ok(())
                    },
                )
                .unwrap();
        }
        assert_eq!(seen, [Size::new(901, 700)]);
        assert_eq!(
            recovery.flow(surface.drawable(), start + Duration::from_secs(5)),
            Wait
        );
        assert_eq!(
            surface.recovery_size(Size::new(820, 620), false),
            Some(Size::new(820, 620))
        );
        assert!(
            recovery
                .finish(
                    Err(Timeout.into()),
                    start + Duration::from_secs(5),
                    no_resize
                )
                .is_err()
        );
    }

    #[test]
    fn failed_reconfiguration_and_unhandled_errors_are_immediately_fatal() {
        for error in [OutOfMemory.into(), pixels::Error::AdapterNotFound] {
            let failure = Recovery::default()
                .finish(Err(error), Instant::now(), no_resize)
                .unwrap_err();
            assert_eq!(failure.operation, "Presentation");
        }
        let failure = Recovery::default()
            .finish(Err(Lost.into()), Instant::now(), || {
                checked("Surface reconfiguration", || {
                    Err(pixels::TextureError::TextureHeight(100000))
                })
            })
            .unwrap_err();
        assert_eq!(failure.operation, "Surface reconfiguration");
        assert!(failure.cause.contains("100000") && failure.cause.contains("lost"));
    }

    #[derive(Default)]
    struct ExitCursor {
        released: Cell<bool>,
        visible: Cell<bool>,
    }

    impl Cursor for ExitCursor {
        fn drawable(&self) -> bool {
            true
        }
        fn check_motion(&self) -> Result<(), String> {
            unreachable!()
        }
        fn grab(&self, mode: CursorGrabMode) -> Result<(), String> {
            assert_eq!(mode, CursorGrabMode::None);
            self.released.set(true);
            Ok(())
        }
        fn visible(&self, visible: bool) {
            self.visible.set(visible);
        }
    }

    #[test]
    fn failed_creation_and_resize_preserve_context_and_clean_up() {
        for (operation, error) in [
            ("Pixels creation", pixels::Error::AdapterNotFound),
            (
                "Surface resize",
                pixels::TextureError::TextureWidth(90000).into(),
            ),
        ] {
            let failure = checked(operation, || Err::<(), _>(error)).unwrap_err();
            let message =
                failure.diagnostic(Extent::default(), Some(Size::new(90000, 720)), "Wayland");
            for item in [
                operation,
                "800x600",
                "90000x720",
                "Wayland",
                "driver",
                "relaunch",
                &failure.cause,
            ] {
                assert!(message.contains(item), "{message}");
            }
            let mut app = demo();
            app.handle_window_event(&WindowEvent::Focused(true));
            app.capture_result(Some(CaptureMode::Locked));
            let cursor = ExitCursor::default();
            assert_eq!(display_exit(&cursor, &mut app, &message), ExitWithCode(1));
            assert!(cursor.released.get() && cursor.visible.get());
            assert_eq!(app.capture_mode(), None);
        }
    }

    #[test]
    fn known_backend_panics_become_failures_and_programming_errors_propagate() {
        for text in [
            "Failed to initialize any backend! Wayland status: unavailable",
            "Error in Surface::configure: invalid size",
        ] {
            let failure = native("Setup", || panic!("{text}")).unwrap_err();
            assert_eq!(failure.cause, text);
        }
        assert!(std::panic::catch_unwind(|| native("Setup", || panic!("unrelated bug"))).is_err());
    }

    #[test]
    fn fatal_surface_device_panics_reach_cleanup_but_validation_panics_propagate() {
        for operation in ["get_current_texture_view", "present"] {
            let prefix =
                format!("Error in Surface::{operation}: Validation Error\n\nCaused by:\n    ");
            for cause in ["Not enough memory left", "Parent device is lost"] {
                let failure = native("Presentation", || panic!("{prefix}{cause}\n")).unwrap_err();
                assert!(failure.cause.contains(cause));
                let cursor = ExitCursor::default();
                assert_eq!(
                    display_exit(&cursor, &mut demo(), &failure.cause),
                    ExitWithCode(1)
                );
                assert!(cursor.released.get() && cursor.visible.get());
            }
            let invalid = std::panic::catch_unwind(|| {
                native("Presentation", || {
                    panic!("{prefix}Surface image is already acquired\n")
                })
            });
            assert!(invalid.is_err());
        }
        let unrelated = std::panic::catch_unwind(|| {
            native("Presentation", || {
                panic!("Error in Device::create_buffer: Parent device is lost")
            })
        });
        assert!(unrelated.is_err());
    }

    #[test]
    fn missing_adapter_override_is_only_translated_during_pixels_creation() {
        let message = "WGPU_ADAPTER_NAME set but no matching adapter found!";
        let failure = native("Pixels creation", || panic!("{message}")).unwrap_err();
        assert_eq!(failure.cause, message);
        assert!(
            std::panic::catch_unwind(|| native("Presentation", || panic!("{message}"))).is_err()
        );
        assert!(
            std::panic::catch_unwind(|| native("Pixels creation", || panic!("{message} other")))
                .is_err()
        );
    }

    #[test]
    fn escape_and_close_exit_in_every_navigation_state() {
        for escape in [false, true] {
            for state in [
                "initial",
                "focused",
                "active",
                "unfocused",
                "paused",
                "restored",
            ] {
                let mut app = demo();
                if state != "initial" {
                    app.handle_window_event(&WindowEvent::Focused(true));
                    app.capture_result((state != "focused").then_some(CaptureMode::Locked));
                }
                match state {
                    "unfocused" => {
                        app.handle_window_event(&WindowEvent::Focused(false));
                    }
                    "paused" | "restored" => {
                        app.suspend_navigation();
                        if state == "restored" {
                            app.left_press();
                            app.capture_result(Some(CaptureMode::Confined));
                        }
                    }
                    _ => {}
                }
                let action = if escape {
                    app.handle_key(Escape, Pressed, false)
                } else {
                    app.handle_window_event(&WindowEvent::CloseRequested)
                };
                assert_eq!(action, HostAction::Exit);
                assert_eq!(app.capture_mode(), None);
            }
        }
    }
}

mod ce012 {
    use super::*;

    const PIXELS: usize = 16 * 16;
    const FRAME_END: usize = 4 + 4 * PIXELS;

    fn guarded_frame(draw: impl FnOnce(&mut RenderTarget<'_>)) -> (Vec<u8>, Vec<f32>) {
        let mut frame = vec![83; FRAME_END + 4];
        let mut depth = vec![-7.0; PIXELS + 2];
        let mut target = RenderTarget::new(
            Extent::new(16, 16).unwrap(),
            &mut frame[4..FRAME_END],
            &mut depth[1..=PIXELS],
        )
        .unwrap();
        target.clear();
        draw(&mut target);
        assert_eq!(&frame[..4], &[83; 4]);
        assert_eq!(&frame[FRAME_END..], &[83; 4]);
        assert_eq!((depth[0], depth[PIXELS + 1]), (-7.0, -7.0));
        (frame[4..FRAME_END].to_vec(), depth[1..=PIXELS].to_vec())
    }

    fn draw(target: &mut RenderTarget<'_>, tris: Vec<Triangle>, texture: TextureView<'_>) {
        render_mesh(
            target,
            &Mesh { tris },
            Vec3::default(),
            Vec3::direction(0.0, 0.0, 1.0),
            &Projection::new(90.0, 1.0, 2.0, 16.0).unwrap(),
            &identity(),
            texture,
        );
    }

    // Nominal projected positions A=(2,14), B=(8,2), C=(cx,14).
    fn triangle([a, b, c]: [f32; 3], cx: f32) -> Triangle {
        Triangle {
            p: [
                Vec3::point(-0.75 * a, -0.75 * a, a),
                Vec3::point(0.0, 0.75 * b, b),
                Vec3::point((cx / 8.0 - 1.0) * c, -0.75 * c, c),
            ],
            uv: [
                Vec2 {
                    u: 0.0,
                    v: 0.0,
                    w: 1.0,
                },
                Vec2 {
                    u: 0.0,
                    v: 1.0,
                    w: 1.0,
                },
                Vec2 {
                    u: 1.0,
                    v: 0.0,
                    w: 1.0,
                },
            ],
            ..Triangle::default()
        }
    }

    fn perspective(az: f32, screen_clip: bool) {
        let cx = if screen_clip { 22.0 } else { 14.0 };
        let texels: Vec<u8> = (0..81).flat_map(|i| [i % 9, i / 9, 173, 0]).collect();
        let mut tri = triangle([az, 4.0, 8.0], cx);
        let mut samples = [(8, 7), if screen_clip { (15, 9) } else { (10, 11) }];
        // Rotate the right crossing through top, left and bottom. The original
        // projected barycentric weights remain the same for each paired sample.
        let original = samples;
        for _ in 0..if screen_clip { 4 } else { 1 } {
            let (frame, depth) = guarded_frame(|target| {
                draw(
                    target,
                    vec![tri.clone()],
                    TextureView::new(9, 9, &texels).unwrap(),
                )
            });
            for ((x, y), (px, py)) in original.into_iter().zip(samples) {
                // Solve y = 14 - 12b, x = 2 + 6b + (cx-2)c at the pixel center.
                let b = (14.0 - (y as f32 + 0.5)) / 12.0;
                let c = (x as f32 + 0.5 - 2.0 - 6.0 * b) / (cx - 2.0);
                let inv_z = (1.0 - b - c) / az + b / 4.0 + c / 8.0;
                let u = (c / 8.0) / inv_z;
                let v = (b / 4.0) / inv_z;
                let i = py * 16 + px;
                let expected = [(8.0 * u) as u8, (8.0 * v) as u8, 173, 255];
                assert_eq!(&frame[i * 4..i * 4 + 4], &expected, "pixel ({px},{py})");
                close(depth[i], (8.0 / 7.0) * (1.0 - 2.0 * inv_z));
            }
            tri.p = tri.p.map(|p| Vec3::point(-p.y, p.x, p.z));
            samples = samples.map(|(x, y)| (y, 15 - x));
        }
    }

    #[test]
    fn ce012_unclipped_perspective() {
        perspective(3.0, false);
    }

    #[test]
    fn ce012_near_clipped_perspective() {
        perspective(1.0, false);
    }

    #[test]
    fn ce012_each_screen_edge_perspective() {
        perspective(3.0, true);
    }

    #[test]
    fn ce012_near_then_each_screen_edge_perspective() {
        perspective(1.0, true);
    }

    #[test]
    fn ce012_opaque_draw_order_and_equal_depth_first_write() {
        let red = [255, 0, 0, 0];
        let blue = [0, 0, 255, 0];
        for second_z in [4.0, 8.0] {
            for reverse in [false, true] {
                let mut draws = [(4.0, red), (second_z, blue)];
                if reverse {
                    draws.reverse();
                }
                let (frame, depth) = guarded_frame(|target| {
                    for (z, color) in draws {
                        draw(
                            target,
                            vec![triangle([z; 3], 14.0)],
                            TextureView::new(1, 1, &color).unwrap(),
                        );
                    }
                });
                let i = 8 * 16 + 8;
                let expected = if second_z == 4.0 && reverse {
                    blue
                } else {
                    red
                };
                assert_eq!(&frame[4 * i..4 * i + 3], &expected[..3]);
                assert_eq!(frame[4 * i + 3], 255);
                close(depth[i], 4.0 / 7.0);
            }
        }
    }

    #[test]
    fn ce012_empty_degenerate_and_invalid_fragments_leave_clear_buffers() {
        let (frame, depth) = guarded_frame(|target| {
            let texture = TextureView::new(1, 1, &[255; 4]).unwrap();
            draw(target, vec![triangle([4.0; 3], 14.0)], texture);
            target.clear();
            draw(target, vec![], texture);
            let mut degenerate = triangle([4.0; 3], 14.0);
            degenerate.p[2] = degenerate.p[1];
            draw(target, vec![degenerate], texture);
            // Finite perspective attributes can still overflow during recovery.
            for (u, w) in [(f32::MAX, 0.125), (1.0, 0.0), (1.0, f32::NAN)] {
                let mut tri = screen_triangle(0.25);
                tri.uv = [Vec2 { u, v: 0.5, w }; 3];
                fill_triangle(target, &tri, texture);
            }
        });
        assert!(frame.chunks_exact(4).all(|pixel| pixel == [0, 0, 0, 255]));
        assert!(depth.iter().all(|&z| z == f32::INFINITY));
    }
}

mod ce019_timing {
    use super::*;
    use crate::renderer::render_mesh_with_count;
    use crate::timing::{
        Capture, MAX_ROWS, Redraw, Row, SurfaceFingerprint, interruption, selection_overrides,
        summarize,
    };
    use crate::{
        app::CaptureMode,
        presentation::{Change, Size},
    };
    use std::time::{Duration, Instant};
    use winit::event::Event;

    #[test]
    fn ce019_excludes_warmup_and_keeps_the_whole_last_interval() {
        let sec = Duration::from_secs;
        let ns = Duration::from_nanos;
        let t = Instant::now();
        let mut capture = Capture::new(sec(10), sec(60), MAX_ROWS).unwrap();

        capture.update(ns(75)).unwrap();
        assert_eq!(capture.redraw(t), Ok(Redraw::Warmup));
        capture.update(ns(125)).unwrap();
        assert_eq!(capture.redraw(t + sec(9)), Ok(Redraw::Warmup));
        capture.update(ns(175)).unwrap();
        assert_eq!(capture.redraw(t + sec(11)), Ok(Redraw::Sample));
        capture.frame(ns(50), ns(60), 16, 12).unwrap();
        capture.update(ns(25)).unwrap();
        capture.update(ns(45)).unwrap();

        assert_eq!(capture.redraw(t + sec(70)), Ok(Redraw::Sample));
        capture.frame(ns(100), ns(200), 16, 9).unwrap();
        assert_eq!(capture.redraw(t + sec(72)), Ok(Redraw::Complete));
        assert_eq!(
            capture.rows(),
            [
                Row {
                    start_ns: 0,
                    interval_ns: 59_000_000_000,
                    update_count: 2,
                    update_ns: 70,
                    render_ns: 50,
                    present_ns: 60,
                    submitted: 16,
                    post_clip: 12,
                },
                Row {
                    start_ns: 59_000_000_000,
                    interval_ns: 2_000_000_000,
                    update_count: 0,
                    update_ns: 0,
                    render_ns: 100,
                    present_ns: 200,
                    submitted: 16,
                    post_clip: 9,
                },
            ]
        );
    }

    #[test]
    fn ce019_row_limit_allows_completion_but_rejects_an_extra_start() {
        let duration = Duration::from_secs(2);
        let t = Instant::now();
        assert!(Capture::new(Duration::ZERO, duration, 0).is_err());
        assert!(Capture::new(Duration::ZERO, duration, MAX_ROWS + 1).is_err());
        let one_sample = || {
            let mut capture = Capture::new(Duration::ZERO, duration, 1).unwrap();
            assert_eq!(capture.redraw(t), Ok(Redraw::Sample));
            capture.frame(Duration::ZERO, Duration::ZERO, 0, 0).unwrap();
            capture
        };
        let mut exact = one_sample();
        assert_eq!(exact.redraw(t + duration), Ok(Redraw::Complete));
        assert_eq!(exact.rows().len(), 1);

        let mut overflow = one_sample();
        assert_eq!(
            overflow.redraw(t + Duration::from_secs(1)),
            Err("capture row limit exceeded")
        );
        assert_eq!(overflow.abort(), 1);
        assert!(overflow.rows().is_empty());
    }

    #[test]
    fn ce019_suspension_discards_completed_and_open_rows() {
        let t = Instant::now();
        let mut capture = Capture::new(Duration::ZERO, Duration::from_secs(60), 3).unwrap();
        assert_eq!(capture.redraw(t), Ok(Redraw::Sample));
        capture.frame(Duration::ZERO, Duration::ZERO, 0, 0).unwrap();
        assert_eq!(
            capture.redraw(t + Duration::from_secs(1)),
            Ok(Redraw::Sample)
        );
        assert_eq!(
            interruption(&Event::Suspended, &Change::Pause),
            Some("window lifecycle interrupted capture")
        );
        assert_eq!(capture.abort(), 2);
        assert!(capture.rows().is_empty());
        assert_eq!(
            capture.redraw(t + Duration::from_secs(80)),
            Err("capture already stopped")
        );
    }

    #[test]
    fn ce019_rejects_an_incomplete_frame_and_backwards_clock() {
        let t = Instant::now();
        let duration = Duration::from_secs(60);
        let mut incomplete = Capture::new(Duration::ZERO, duration, 2).unwrap();
        assert_eq!(incomplete.redraw(t), Ok(Redraw::Sample));
        assert_eq!(
            incomplete.redraw(t + duration),
            Err("previous redraw did not finish")
        );
        assert!(incomplete.rows().is_empty());
        let mut backwards = Capture::new(duration, duration, 2).unwrap();
        assert_eq!(backwards.redraw(t + duration), Ok(Redraw::Warmup));
        assert_eq!(backwards.redraw(t), Err("monotonic clock went backwards"));
    }

    #[test]
    fn ce019_rejects_an_observed_output_change_even_after_restore() {
        let t = Instant::now();
        let secs = Duration::from_secs;
        let expected = SurfaceFingerprint {
            monitor_id: Some(3),
            physical: Size::new(800, 600),
            monitor_size: Some(Size::new(2560, 1440)),
            monitor_refresh_millihertz: Some(59_951),
            window_scale: 1.0,
            monitor_scale: Some(1.0),
            capture_mode: CaptureMode::Locked,
        };
        let other_output = SurfaceFingerprint {
            monitor_id: Some(4),
            ..expected
        };
        let other_mode = SurfaceFingerprint {
            monitor_refresh_millihertz: Some(60_000),
            ..expected
        };
        let other_scale = SurfaceFingerprint {
            monitor_scale: Some(2.0),
            ..expected
        };
        let other_size = SurfaceFingerprint {
            monitor_size: Some(Size::new(1920, 1080)),
            ..expected
        };
        // Include a change on the redraw that would close the last interval.
        for (changed, at) in [
            (other_output, 4),
            (other_scale, 4),
            (other_size, 4),
            (other_mode, 12),
        ] {
            let mut capture = Capture::new(secs(2), secs(10), 8).unwrap();
            let unmapped = SurfaceFingerprint {
                monitor_id: None,
                monitor_size: None,
                monitor_refresh_millihertz: None,
                monitor_scale: None,
                ..expected
            };
            assert_eq!(capture.redraw_on_surface(t, unmapped), Ok(Redraw::Warmup));
            assert_eq!(
                capture.redraw_on_surface(t + secs(1), expected),
                Ok(Redraw::Warmup)
            );
            assert_eq!(
                capture.redraw_on_surface(t + secs(2), expected),
                Ok(Redraw::Sample)
            );
            capture.frame(Duration::ZERO, Duration::ZERO, 0, 0).unwrap();
            assert_eq!(
                capture.redraw_on_surface(t + secs(3), expected),
                Ok(Redraw::Sample)
            );
            capture.frame(Duration::ZERO, Duration::ZERO, 0, 0).unwrap();
            assert_eq!(
                capture.redraw_on_surface(t + secs(at), changed),
                Err("display identity, size, scale, refresh or cursor capture changed"),
            );
            assert_eq!(capture.rows().len(), 1);
            assert_eq!(
                capture.redraw_on_surface(t + secs(at + 1), expected),
                Err("capture already stopped"),
            );
            assert_eq!(capture.abort(), 2);
            assert!(capture.rows().is_empty());
        }
    }

    #[test]
    fn ce019_records_power_preference_with_adapter_selection_overrides() {
        let fields = selection_overrides(|key| match key {
            "WGPU_POWER_PREF" => Some("high".into()),
            "WGPU_ADAPTER_NAME" => Some("Iris Xe".into()),
            "WINIT_UNIX_BACKEND" => Some("wayland".into()),
            _ => None,
        });
        assert_eq!(
            fields,
            [
                ("WGPU_BACKEND", "unset".to_owned()),
                ("WGPU_ADAPTER_NAME", "Iris Xe".to_owned()),
                ("WGPU_POWER_PREF", "high".to_owned()),
                ("WINIT_UNIX_BACKEND", "wayland".to_owned()),
            ],
        );
    }

    #[test]
    fn ce019_summary_uses_nearest_rank_and_a_strict_budget() {
        let budget = 16_670_000;
        let values = (0..20).rev().map(|offset| budget - 10 + offset);
        let summary = summarize(values).unwrap();
        assert_eq!(summary.count, 20);
        assert_eq!(summary.mean, budget as f64 - 0.5);
        assert_eq!(summary.median, budget - 1);
        assert_eq!(summary.p95, budget + 8);
        assert_eq!(summary.p99, budget + 9);
        assert_eq!(summary.max, budget + 9);
        assert_eq!(summary.above, 9);
        assert_eq!(summary.fraction_above, 0.45);
        assert!(summarize(std::iter::empty()).is_none());
    }

    #[test]
    fn ce019_counts_rasterizer_inputs_after_culling_and_screen_clipping() {
        let extent = Extent::new(8, 8).unwrap();
        let mut frame = vec![0; extent.pixels() * 4];
        let mut depth = vec![f32::INFINITY; extent.pixels()];
        let mut target = RenderTarget::new(extent, &mut frame, &mut depth).unwrap();
        let triangle = Triangle {
            p: [
                Vec3::point(-10.0, 0.0, 2.0),
                Vec3::point(0.0, 1.0, 2.0),
                Vec3::point(0.0, -1.0, 2.0),
            ],
            ..Triangle::default()
        };
        let backface = Triangle {
            p: [triangle.p[0], triangle.p[2], triangle.p[1]],
            ..triangle.clone()
        };
        let mesh = Mesh {
            tris: vec![triangle, backface],
        };
        let count = render_mesh_with_count::<true>(
            &mut target,
            &mesh,
            Vec3::point(0.0, 0.0, 0.0),
            Vec3::direction(0.0, 0.0, 1.0),
            &Projection::new(90.0, 1.0, 0.1, 1000.0).unwrap(),
            &identity(),
            TextureView::new(1, 1, &[255; 4]).unwrap(),
        );
        assert_eq!(count, 2);
    }
}

mod ce020_replay {
    use super::{ce015::Fake, *};
    use crate::{
        FrameClock, abort_timed_navigation,
        app::{App, CaptureMode, DemoConfig, HostAction},
        apply_timed_action,
        replay::{self, Assets},
        timing::{Attempt, Capture, Redraw},
    };
    use std::{
        ffi::OsStr,
        fs,
        time::{Duration, Instant},
    };
    use winit::{
        event::{ElementState, VirtualKeyCode, WindowEvent},
        event_loop::ControlFlow,
    };

    fn assert_pose(elapsed: Duration, expected: [f32; 4]) {
        let pose = replay::pose(elapsed);
        same_position(pose.position, Vec3::point(expected[0], 1.7, expected[1]));
        assert_eq!(pose.position.w, 1.0);
        close(pose.yaw, expected[2]);
        close(pose.pitch, expected[3]);
    }

    fn fixture() -> (ReferenceTemp, DemoConfig) {
        let temp = ReferenceTemp::new();
        let demo = DemoConfig::reference(&temp.0);
        fs::create_dir_all(demo.mesh_path.parent().unwrap()).unwrap();
        fs::copy(reference_path("scene.obj"), &demo.mesh_path).unwrap();
        fs::copy(reference_path("orientation.png"), &demo.texture_path).unwrap();
        (temp, demo)
    }

    fn activate(app: &mut App) {
        assert_eq!(
            app.handle_window_event(&WindowEvent::Focused(true)),
            HostAction::Capture
        );
        assert!(app.capture_result(Some(CaptureMode::Locked)));
    }

    #[test]
    fn ce020_replays_exact_keys_and_interpolates_each_column() {
        for (seconds, expected) in [
            (0, [0.0, 0.0, 0.0, 0.0]),
            (5, [0.0, 5.0, 0.0, -0.35]),
            (10, [3.0, 5.0, 0.65, -0.2]),
            (15, [-3.0, 5.0, -0.65, -0.2]),
            (20, [0.0, 0.0, 0.0, 0.0]),
            (45, [0.0, 5.0, 0.0, -0.35]),
            (60, [0.0, 0.0, 0.0, 0.0]),
        ] {
            assert_pose(Duration::from_secs(seconds), expected);
        }
        for (millis, expected) in [
            (2_500, [0.0, 2.5, 0.0, -0.175]),
            (7_500, [1.5, 5.0, 0.325, -0.275]),
            (12_500, [0.0, 5.0, 0.0, -0.2]),
            (17_500, [-1.5, 2.5, -0.325, -0.1]),
            (37_500, [-1.5, 2.5, -0.325, -0.1]),
        ] {
            assert_pose(Duration::from_millis(millis), expected);
        }
        let before_wrap = Duration::from_secs(20) - Duration::from_nanos(1);
        assert!(replay::pose(before_wrap).position.z > 0.0);
        assert!(
            replay::pose(Duration::from_secs(20) + Duration::from_nanos(1))
                .position
                .z
                > 0.0
        );
        let largest = replay::pose(Duration::MAX);
        assert!(largest.position.x.is_finite() && largest.position.z.is_finite());
    }

    #[test]
    fn ce020_rejects_unknown_options_and_requires_an_output_path() {
        for capture in [false, true] {
            assert_eq!(replay::requested(None, capture), Ok(false));
            assert!(replay::requested(Some(OsStr::new("")), capture).is_err());
            assert!(replay::requested(Some(OsStr::new("reference-v2")), capture).is_err());
        }
        let route = Some(OsStr::new("reference-v1"));
        assert!(replay::requested(route, false).is_err());
        assert_eq!(replay::requested(route, true), Ok(true));
    }

    #[test]
    fn ce020_checks_exact_asset_identity_and_decodes_the_verified_bytes() {
        let (_temp, demo) = fixture();
        let assets = Assets::load(&demo).unwrap();
        let mut mesh = fs::read(&demo.mesh_path).unwrap();
        mesh[0] ^= 1;
        fs::write(&demo.mesh_path, &mesh).unwrap();
        let error = Assets::load(&demo).err().unwrap();
        assert!(error.contains("scene.obj") && error.contains("SHA-256 mismatch"));

        fs::copy(reference_path("scene.obj"), &demo.mesh_path).unwrap();
        let mut texture = fs::read(&demo.texture_path).unwrap();
        texture[0] ^= 1;
        fs::write(&demo.texture_path, &texture).unwrap();
        let error = Assets::load(&demo).err().unwrap();
        assert!(error.contains("orientation.png") && error.contains("SHA-256 mismatch"));

        // The replay App consumes only the already verified in-memory pair.
        fs::remove_file(&demo.mesh_path).unwrap();
        fs::remove_file(&demo.texture_path).unwrap();
        let app = App::new_replay(Extent::new(8, 8).unwrap(), &demo, &assets).unwrap();
        assert_eq!(app.asset_metrics(), (16, (32, 32), 4096));
        assert_eq!(
            app.source_mesh_bounds(),
            [(-6.0, 6.0), (0.0, 5.0), (3.0, 14.0)]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn ce020_rejects_directory_and_fifo_assets() {
        use std::{io::Write, process::Command};

        let (_temp, demo) = fixture();
        fs::remove_file(&demo.mesh_path).unwrap();
        fs::create_dir(&demo.mesh_path).unwrap();
        let error = Assets::load(&demo).err().unwrap();
        assert!(error.contains("scene.obj") && error.contains("must be a regular file"));
        fs::remove_dir(&demo.mesh_path).unwrap();

        assert!(
            Command::new("mkfifo")
                .arg(&demo.mesh_path)
                .status()
                .unwrap()
                .success()
        );
        // Give a regressed reader enough data to reach the byte cap instead
        // of hanging the test on open or read. Linux permits a FIFO RDWR open.
        let mut endpoint = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&demo.mesh_path)
            .unwrap();
        endpoint.write_all(&[0; 810]).unwrap();
        let error = Assets::load(&demo).err().unwrap();
        assert!(error.contains("scene.obj") && error.contains("must be a regular file"));
    }

    #[test]
    fn ce020_host_abort_releases_and_recaptures_live_without_stale_input() {
        for (focus_lost, reason) in [(true, "focus lost"), (false, "window moved")] {
            let (temp, demo) = fixture();
            let assets = Assets::load(&demo).unwrap();
            let mut app = App::new_replay(Extent::new(8, 8).unwrap(), &demo, &assets).unwrap();
            let path = temp.0.join("attempt");
            let mut timing = Some(Attempt::start(path.clone(), true, true).unwrap());
            let cursor = Fake::default();
            let mut clock = FrameClock::default();
            let action = app.handle_window_event(&WindowEvent::Focused(true));
            assert_eq!(
                apply_timed_action(&cursor, &mut app, &mut clock, &mut timing, action, None),
                None
            );
            assert_eq!(cursor.log.take(), ["motion", "lock", "hide"]);
            app.handle_key(VirtualKeyCode::W, ElementState::Pressed, false);
            app.handle_device_event(&DeviceEvent::MouseMotion {
                delta: (100.0, 50.0),
            });
            let now = Instant::now();
            clock.tick(now);

            let flow = if focus_lost {
                let action = app.handle_window_event(&WindowEvent::Focused(false));
                apply_timed_action(
                    &cursor,
                    &mut app,
                    &mut clock,
                    &mut timing,
                    action,
                    Some(reason),
                )
            } else {
                abort_timed_navigation(&cursor, &mut app, &mut clock, &mut timing, reason)
            };
            assert_eq!(flow, None);
            assert!(timing.is_none());
            assert!(!app.replaying());
            assert_eq!(app.capture_mode(), None);
            assert_eq!(cursor.log.take(), ["release", "show"]);
            assert_eq!(clock.tick(now + Duration::from_secs(1)), Duration::ZERO);
            let log = fs::read_to_string(path.join("attempt.txt")).unwrap();
            assert!(log.contains("status=aborted") && log.contains(reason));
            assert!(!path.join("frames.csv").exists());

            if focus_lost {
                assert_eq!(app.left_press(), HostAction::None);
            }
            let action = app.handle_window_event(&WindowEvent::Focused(true));
            assert_eq!(
                apply_timed_action(&cursor, &mut app, &mut clock, &mut timing, action, None),
                None
            );
            assert_eq!(app.capture_mode(), None);
            assert!(cursor.log.take().is_empty());
            let action = app.left_press();
            assert_eq!(
                apply_timed_action(&cursor, &mut app, &mut clock, &mut timing, action, None),
                None
            );
            assert_eq!(app.capture_mode(), Some(CaptureMode::Locked));
            assert_eq!(cursor.log.take(), ["motion", "lock", "hide"]);
            // A repeat from a key held through the transition cannot activate it.
            app.handle_key(VirtualKeyCode::W, ElementState::Pressed, false);
            app.update(Duration::from_millis(20));
            same_position(app.camera().position, Vec3::point(0.0, 1.7, 0.0));
            assert_eq!((app.camera().yaw, app.camera().pitch), (0.0, 0.0));
            app.handle_key(VirtualKeyCode::W, ElementState::Released, false);
            app.handle_key(VirtualKeyCode::W, ElementState::Pressed, false);
            app.update(Duration::from_millis(20));
            assert!(app.camera().position.z > 0.0);
        }
    }

    #[test]
    fn ce020_host_exit_takes_priority_over_replay_restoration() {
        for close_window in [false, true] {
            let (temp, demo) = fixture();
            let assets = Assets::load(&demo).unwrap();
            let mut app = App::new_replay(Extent::new(8, 8).unwrap(), &demo, &assets).unwrap();
            activate(&mut app);
            let path = temp.0.join("attempt");
            let mut timing = Some(Attempt::start(path.clone(), true, true).unwrap());
            let cursor = Fake::default();
            let action = if close_window {
                app.handle_window_event(&WindowEvent::CloseRequested)
            } else {
                app.handle_key(VirtualKeyCode::Escape, ElementState::Pressed, false)
            };
            assert_eq!(
                apply_timed_action(
                    &cursor,
                    &mut app,
                    &mut FrameClock::default(),
                    &mut timing,
                    action,
                    Some("interruption"),
                ),
                Some(ControlFlow::Exit)
            );
            assert_eq!(cursor.log.take(), ["release", "show"]);
            assert!(timing.is_none());
            let log = fs::read_to_string(path.join("attempt.txt")).unwrap();
            assert!(log.contains("status=aborted") && log.contains("exit requested"));
        }
    }

    #[test]
    fn ce020_suppresses_motion_and_keeps_normal_exit_and_focus_input() {
        let (_temp, demo) = fixture();
        let assets = Assets::load(&demo).unwrap();
        let extent = Extent::new(8, 8).unwrap();
        for (replaying, mut app) in [
            (false, App::new(extent, &demo).unwrap()),
            (true, App::new_replay(extent, &demo, &assets).unwrap()),
        ] {
            activate(&mut app);
            assert_eq!(
                app.handle_key(VirtualKeyCode::W, ElementState::Pressed, false),
                HostAction::None
            );
            app.handle_device_event(&DeviceEvent::MouseMotion { delta: (20.0, 4.0) });
            app.update(Duration::from_millis(20));
            if replaying {
                same_position(app.camera().position, Vec3::point(0.0, 1.7, 0.0));
                assert_eq!(app.camera().yaw, 0.0);
                assert_eq!(app.camera().pitch, 0.0);
            } else {
                assert!(app.camera().position.z > 0.0);
                assert!(app.camera().yaw < 0.0);
                assert!(app.camera().pitch < 0.0);
            }
            assert_eq!(
                app.handle_window_event(&WindowEvent::Focused(false)),
                HostAction::Release
            );
            assert_eq!(
                app.handle_window_event(&WindowEvent::Focused(true)),
                HostAction::None
            );
            assert_eq!(app.left_press(), HostAction::Capture);
            assert!(app.capture_result(Some(CaptureMode::Confined)));
            assert_eq!(
                app.handle_key(VirtualKeyCode::Escape, ElementState::Pressed, false),
                HostAction::Exit
            );
            assert_eq!(
                app.handle_window_event(&WindowEvent::CloseRequested),
                HostAction::Exit
            );
        }
    }

    #[test]
    fn ce020_restarts_at_row_zero_and_charges_one_update_to_each_sample() {
        let (_temp, demo) = fixture();
        let extent = Extent::new(8, 8).unwrap();
        let assets = Assets::load(&demo).unwrap();
        let mut app = App::new_replay(extent, &demo, &assets).unwrap();
        activate(&mut app);
        let mut capture =
            Capture::new(Duration::from_secs(10), Duration::from_secs(60), 3).unwrap();
        let first = Instant::now();
        let at = |seconds| first + Duration::from_secs(seconds);
        let warmup_clock = || panic!("warmup should have no measured update");
        assert_eq!(capture.redraw(at(0)), Ok(Redraw::Warmup));
        capture.update_replay(&mut app, warmup_clock).unwrap();
        same_position(app.camera().position, Vec3::point(0.0, 1.7, 0.0));
        assert_eq!(capture.redraw(at(5)), Ok(Redraw::Warmup));
        capture.update_replay(&mut app, warmup_clock).unwrap();
        same_position(app.camera().position, Vec3::point(0.0, 1.7, 5.0));
        close(app.camera().pitch, -0.35);

        let mut measure = |seconds, update_ns| {
            assert_eq!(capture.redraw(at(seconds)), Ok(Redraw::Sample));
            let mut stamps =
                [at(seconds), at(seconds) + Duration::from_nanos(update_ns)].into_iter();
            capture
                .update_replay(&mut app, || stamps.next().unwrap())
                .unwrap();
            assert!(stamps.next().is_none());
            capture
                .frame(Duration::ZERO, Duration::ZERO, 16, 0)
                .unwrap();
            (app.camera().position, app.camera().yaw, app.camera().pitch)
        };
        let (position, yaw, pitch) = measure(11, 30);
        same_position(position, Vec3::point(0.0, 1.7, 0.0));
        assert_eq!((yaw, pitch), (0.0, 0.0));
        let (position, _, pitch) = measure(13, 50);
        same_position(position, Vec3::point(0.0, 1.7, 2.0));
        close(pitch, -0.14);

        assert_eq!(capture.redraw(at(72)), Ok(Redraw::Complete));
        assert!(capture.update_replay(&mut app, warmup_clock).is_err());
        let rows = capture.rows();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (rows[0].start_ns, rows[0].update_count, rows[0].update_ns),
            (0, 1, 30)
        );
        assert_eq!(
            (rows[1].start_ns, rows[1].update_count, rows[1].update_ns),
            (2_000_000_000, 1, 50)
        );
        assert_eq!(rows[1].interval_ns, 59_000_000_000);
    }
}
