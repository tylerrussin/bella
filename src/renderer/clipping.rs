use crate::geometry::Triangle;
use crate::math::vec3::Vec3;
use crate::math::vec2::Vec2;
use crate::math::mat4::Projection;

/// Interpolate ordinary UVs through both view planes before the perspective divide.
pub(crate) fn clip_view(triangle: &Triangle, projection: &Projection) -> impl Iterator<Item = Triangle> {
    let (near, far) = projection.planes();
    clip_z(triangle, near, 1.0).flat_map(move |part| clip_z(&part, far, -1.0))
}

fn clip_z(triangle: &Triangle, z: f32, normal_z: f32) -> impl Iterator<Item = Triangle> + use<> {
    let mut first = Triangle::default();
    let mut second = Triangle::default();
    let count = triangle_clip_against_plane(
        Vec3::point(0.0, 0.0, z),
        Vec3::direction(0.0, 0.0, normal_z),
        triangle,
        &mut first,
        &mut second,
    );
    [first, second].into_iter().take(count)
}

pub fn triangle_clip_against_plane(plane_p: Vec3, mut plane_n: Vec3, in_tri: &Triangle, out_tri1: &mut Triangle, out_tri2: &mut Triangle) -> usize {
    // Confirm plane is normalised
    plane_n = plane_n.normalize();

    // Return signed shortest distance from point to plane, plane normal must be normalised
    let dist = |p: Vec3| -> f32 {
        plane_n.dot(p) - plane_n.dot(plane_p)
    };

    let inside = in_tri.p.map(|p| dist(p) >= 0.0);
    if inside.iter().all(|&keep| keep) {
        *out_tri1 = in_tri.clone();
        return 1;
    }
    if !inside.iter().any(|&keep| keep) {
        return 0;
    }

    // Only crossing triangles need classification storage.
    let mut inside_points: Vec<Vec3> = Vec::new();
    let mut outside_points: Vec<Vec3> = Vec::new();

    // UV arrays
    let mut inside_uvs: Vec<Vec2> = Vec::new();
    let mut outside_uvs: Vec<Vec2> = Vec::new();




    // Grouping vertices by side reverses cyclic order exactly when the
    // middle vertex is the only one on its side. Keep UVs paired on swaps.
    let reverse = |tri: &mut Triangle| {
        tri.p.swap(1, 2);
        tri.uv.swap(1, 2);
    };

    // Classify each point
    for (i, keep) in inside.into_iter().enumerate() {
        let p = in_tri.p[i];
        let uv = in_tri.uv[i];

        if keep {
            inside_points.push(p);
            inside_uvs.push(uv);
        } else {
            outside_points.push(p);
            outside_uvs.push(uv);
        }
    }

    // UV version of Vec3 Intersect Plane
    let interpolate_uv = |start_p: Vec3, end_p: Vec3, start_uv: Vec2, end_uv: Vec2| -> Vec2 {
        let start_dist = dist(start_p);
        let end_dist = dist(end_p);

        let t = start_dist / (start_dist - end_dist);

        Vec2 {
            u: start_uv.u + t * (end_uv.u - start_uv.u),
            v: start_uv.v + t * (end_uv.v - start_uv.v),
            w: start_uv.w + t * (end_uv.w - start_uv.w),
        }
    };


    if inside_points.len() == 1 && outside_points.len() == 2 {
        // Triangle should be clipped. as two points ie outside
        // the plane, the triangle simple becoms a smaller triangle
        
        // Copy apperance info to new triangle
        out_tri1.c = in_tri.c; //RED;
        out_tri1.avg_z = in_tri.avg_z;

        // The inside point is valid, so keep that...
        out_tri1.p[0] = inside_points[0];
        out_tri1.uv[0] = inside_uvs[0];

        // but the two new points are at the locations where the 
        // original sides of the triangle(lines) intersect with the plane
        out_tri1.p[1] = Vec3::intersect_plane(plane_p, plane_n, inside_points[0], outside_points[0]);
        out_tri1.p[2] = Vec3::intersect_plane(plane_p, plane_n, inside_points[0], outside_points[1]);


        out_tri1.uv[1] = interpolate_uv(
            inside_points[0],
            outside_points[0],
            inside_uvs[0],
            outside_uvs[0],
        );

        out_tri1.uv[2] = interpolate_uv(
            inside_points[0],
            outside_points[1],
            inside_uvs[0],
            outside_uvs[1],
        );

        if inside[1] {
            reverse(out_tri1);
        }
        return 1;
    }
    if inside_points.len() == 2 && outside_points.len() == 1 {
        // Triangle should be clippled. two points lie inside the plane,
        // the clipped triangle becomes a quad. fortunetly, we can 
        // represetn a quad with two new triangles

        // Copy appearance info to new triangles
        out_tri1.c = in_tri.c; // BLUE;
        out_tri1.avg_z = in_tri.avg_z;

        out_tri2.c = in_tri.c; // GREEN;
        out_tri2.avg_z = in_tri.avg_z;

        //the first tri consists of the two inside points and a new
        //point determined by the locatio nwhere one side of the triangle
        //intersects with the plane
        out_tri1.p[0] = inside_points[0];
        out_tri1.p[1] = inside_points[1];
        out_tri1.p[2] = Vec3::intersect_plane(plane_p, plane_n, inside_points[0], outside_points[0]);

        out_tri1.uv[0] = inside_uvs[0];
        out_tri1.uv[1] = inside_uvs[1];
        out_tri1.uv[2] = interpolate_uv(
            inside_points[0],
            outside_points[0],
            inside_uvs[0],
            outside_uvs[0],
        );

        // the second triangle is composed of one of the inside points, a
        // new point determined by the intersectio of the other side of the 
        // triangle and the plane, and the newl created point avove
        out_tri2.p[0] = inside_points[1];
        out_tri2.p[1] = out_tri1.p[2];
        out_tri2.p[2] = Vec3::intersect_plane(plane_p, plane_n, inside_points[1], outside_points[0]);

        out_tri2.uv[0] = inside_uvs[1];
        out_tri2.uv[1] = out_tri1.uv[2];
        out_tri2.uv[2] = interpolate_uv(
            inside_points[1],
            outside_points[0],
            inside_uvs[1],
            outside_uvs[0],
        );


        // The shared edge must run in opposite directions in the two pieces.
        if !inside[1] {
            reverse(out_tri1);
        } else {
            reverse(out_tri2);
        }
        return 2;
    }
    return 0;
}