use crate::{
    editor::Editor,
    level::Level,
    scene::{Scene, Texture},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Edit,
    Preview,
}

pub struct Builder {
    pub editor: Editor,
    pub brush: Option<crate::brush_editor::BrushEditor>,
    pub textures: Vec<Texture>,
    pub scene: Scene,
    pub mode: Mode,
    pub ctrl: bool,
    pub keys: std::collections::HashSet<winit::event::VirtualKeyCode>,
}

/// Conservative circle versus blocked cells, including the missing-floor boundary.
pub fn walkable(level: &Level, x: f32, z: f32) -> bool {
    use crate::level::{GRID, TILE};
    const R: f32 = 0.22;
    if !x.is_finite()
        || !z.is_finite()
        || x < R
        || z < R
        || x > GRID as f32 * TILE - R
        || z > GRID as f32 * TILE - R
    {
        return false;
    }
    for cz in ((z - R) / TILE).floor() as i32..=((z + R) / TILE).floor() as i32 {
        for cx in ((x - R) / TILE).floor() as i32..=((x + R) / TILE).floor() as i32 {
            let blocked = cx < 0 || cz < 0 || cx >= GRID as i32 || cz >= GRID as i32 || {
                let c = level.cells[cz as usize * GRID + cx as usize];
                c.floor.is_none() || c.wall.is_some()
            };
            if blocked {
                let nx = x.clamp(cx as f32 * TILE, (cx + 1) as f32 * TILE);
                let nz = z.clamp(cz as f32 * TILE, (cz + 1) as f32 * TILE);
                if (x - nx).powi(2) + (z - nz).powi(2) < R * R {
                    return false;
                }
            }
        }
    }
    true
}

/// Substeps smaller than the radius prevent tunneling; separate axes allow sliding.
pub fn move_player(
    level: &Level,
    from: crate::math::vec3::Vec3,
    dx: f32,
    dz: f32,
) -> crate::math::vec3::Vec3 {
    let mut p = from;
    p.y = 1.7;
    if !dx.is_finite() || !dz.is_finite() {
        return p;
    }
    let steps = (dx.abs().max(dz.abs()) / 0.1).ceil().max(1.0) as usize;
    for _ in 0..steps {
        if walkable(level, p.x + dx / steps as f32, p.z) {
            p.x += dx / steps as f32;
        }
        if walkable(level, p.x, p.z + dz / steps as f32) {
            p.z += dz / steps as f32;
        }
    }
    p.y = 1.7;
    p
}
