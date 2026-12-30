use crate::math::vec3::Vec3;
use crate::math::vec2::Vec2;

#[derive(Clone)]
pub struct Triangle {
    pub p: [Vec3; 3],
    pub uv: [Vec2; 3],
    pub c: f32,
    pub avg_z: f32,
}

impl Default for Triangle {
    fn default() -> Self {
        Triangle {
            p: [
                Vec3 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
                Vec3 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
                Vec3 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            ],
            uv: [
                Vec2 { u: 0.0, v: 0.0, w: 1.0 },
                Vec2 { u: 0.0, v: 0.0, w: 1.0 },
                Vec2 { u: 0.0, v: 0.0, w: 1.0 },
            ],
            c: 0.0,
            avg_z: 0.0,
        }
    }
}