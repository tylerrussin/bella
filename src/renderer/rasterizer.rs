use super::{RenderTarget, TextureView};
use crate::geometry::Triangle;
use crate::math::vec3::Vec3;

fn set_pixel(frame: &mut [u8], x: usize, y: usize, width: usize, r: u8, g: u8, b: u8) {
    let i = (y * width + x) * 4;
    frame[i] = r;
    frame[i + 1] = g;
    frame[i + 2] = b;
    frame[i + 3] = 255;
}

fn edge(a: Vec3, b: Vec3, p: Vec3) -> f32 {
    (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)
}

pub fn fill_triangle(target: &mut RenderTarget<'_>, tri: &Triangle, texture: TextureView<'_>) {
    if !tri.c.is_finite()
        || tri
            .p
            .iter()
            .any(|p| ![p.x, p.y, p.z, p.w].into_iter().all(f32::is_finite))
        || tri
            .uv
            .iter()
            .any(|uv| !uv.u.is_finite() || !uv.v.is_finite() || !uv.w.is_finite() || uv.w <= 0.0)
    {
        return;
    }
    let (width, height) = target.dimensions();
    let (width, height) = (width as usize, height as usize);
    let (frame, depth_buffer) = target.buffers();
    let p0 = tri.p[0];
    let p1 = tri.p[1];
    let p2 = tri.p[2];

    let min_x = p0.x.min(p1.x).min(p2.x).floor().max(0.0) as usize;

    let max_x = (p0.x.max(p1.x).max(p2.x).ceil() as usize).min(width - 1);

    let min_y = p0.y.min(p1.y).min(p2.y).floor().max(0.0) as usize;

    let max_y = (p0.y.max(p1.y).max(p2.y).ceil() as usize).min(height - 1);

    let area = edge(p0, p1, p2);

    if !area.is_finite() || area.abs() < 0.000001 {
        return;
    }

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let pixel = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 0.0);

            let w0 = edge(p1, p2, pixel) / area;
            let w1 = edge(p2, p0, pixel) / area;
            let w2 = edge(p0, p1, pixel) / area;

            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                let depth = w0 * p0.z + w1 * p1.z + w2 * p2.z;

                let index = y * width + x;

                if depth.is_finite() && depth < depth_buffer[index] {
                    let u_over_w = w0 * tri.uv[0].u + w1 * tri.uv[1].u + w2 * tri.uv[2].u;

                    let v_over_w = w0 * tri.uv[0].v + w1 * tri.uv[1].v + w2 * tri.uv[2].v;

                    let one_over_w = w0 * tri.uv[0].w + w1 * tri.uv[1].w + w2 * tri.uv[2].w;

                    if !one_over_w.is_finite() || one_over_w <= 0.0 {
                        continue;
                    }
                    let u = u_over_w / one_over_w;
                    let v = v_over_w / one_over_w;
                    if !u.is_finite() || !v.is_finite() {
                        continue;
                    }

                    depth_buffer[index] = depth;
                    let color = texture.sample(u, v);

                    let new_color = (
                        (tri.c * color.0) as u8,
                        (tri.c * color.1) as u8,
                        (tri.c * color.2) as u8,
                    );

                    set_pixel(frame, x, y, width, new_color.0, new_color.1, new_color.2);
                }
            }
        }
    }
}
