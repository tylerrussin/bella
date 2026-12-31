//! Versioned, deterministic grid maps and their shared engine geometry.
use std::path::Path;

use crate::geometry::{Mesh, Triangle};
use crate::math::{vec2::Vec2, vec3::Vec3};
use crate::scene::{Scene, Texture};

pub const GRID: usize = 16;
pub const TILE: f32 = 2.0;
pub const WALL_HEIGHT: f32 = 3.0;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Cell {
    pub floor: Option<usize>,
    pub wall: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    pub cells: [Cell; GRID * GRID],
    pub spawn: (usize, usize),
}

impl Level {
    pub fn starter(textures: &[Texture]) -> Self {
        let find = |name: &str| textures.iter().position(|t| t.name == name).unwrap_or(0);
        let floor = find("normal/dark/dark_texture1_text.png");
        let wall = find("normal/orange/orange_texture1_text.png");
        let mut level = Self {
            cells: [Cell::default(); GRID * GRID],
            spawn: (8, 7),
        };
        for z in 3..13 {
            for x in 3..13 {
                level.cells[z * GRID + x] = Cell {
                    floor: Some(floor),
                    wall: if x == 3 || x == 12 || z == 3 || z == 12 {
                        Some(wall)
                    } else {
                        None
                    },
                };
            }
        }
        level
    }

    pub fn spawn_position(&self) -> Vec3 {
        Vec3::point(
            (self.spawn.0 as f32 + 0.5) * TILE,
            1.7,
            (self.spawn.1 as f32 + 0.5) * TILE,
        )
    }

    pub fn validate(&self, texture_count: usize) -> Result<(), String> {
        if self.spawn.0 >= GRID || self.spawn.1 >= GRID {
            return Err("Spawn is outside the map".into());
        }
        let cell = self.cells[self.spawn.1 * GRID + self.spawn.0];
        if cell.floor.is_none() || cell.wall.is_some() {
            return Err("Spawn needs a floor without a wall".into());
        }
        if self
            .cells
            .iter()
            .flat_map(|c| [c.floor, c.wall])
            .flatten()
            .any(|i| i >= texture_count)
        {
            return Err("Map references an unknown texture".into());
        }
        Ok(())
    }

    pub fn encode(&self, textures: &[Texture]) -> Result<String, String> {
        self.validate(textures.len())?;
        let mut out = format!("BELLA_LEVEL 1\nspawn {} {}\n", self.spawn.0, self.spawn.1);
        for (i, cell) in self.cells.iter().enumerate() {
            for (kind, material) in [("floor", cell.floor), ("wall", cell.wall)] {
                if let Some(material) = material {
                    out.push_str(&format!(
                        "{kind} {} {} {}\n",
                        i % GRID,
                        i / GRID,
                        textures[material].name
                    ));
                }
            }
        }
        Ok(out)
    }

    pub fn decode(source: &str, textures: &[Texture]) -> Result<Self, String> {
        let mut lines = source.lines();
        if lines.next() != Some("BELLA_LEVEL 1") {
            return Err("Expected BELLA_LEVEL 1 header".into());
        }
        let mut level = Self {
            cells: [Cell::default(); GRID * GRID],
            spawn: (0, 0),
        };
        let mut has_spawn = false;
        for (line, text) in lines.enumerate() {
            let parts: Vec<_> = text.split_whitespace().collect();
            if parts.is_empty() || parts[0].starts_with('#') {
                continue;
            }
            let parse = || -> Result<(usize, usize), String> {
                let x = parts
                    .get(1)
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|x| *x < GRID);
                let z = parts
                    .get(2)
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|z| *z < GRID);
                x.zip(z)
                    .ok_or_else(|| format!("Line {}: invalid grid coordinates", line + 2))
            };
            let (x, z) = parse()?;
            match parts[0] {
                "spawn" if parts.len() == 3 && !has_spawn => {
                    level.spawn = (x, z);
                    has_spawn = true;
                }
                "floor" | "wall" if parts.len() == 4 => {
                    let material = textures
                        .iter()
                        .position(|t| t.name == parts[3])
                        .ok_or_else(|| {
                            format!("Line {}: missing texture {}", line + 2, parts[3])
                        })?;
                    let cell = &mut level.cells[z * GRID + x];
                    let slot = if parts[0] == "floor" {
                        &mut cell.floor
                    } else {
                        &mut cell.wall
                    };
                    if slot.replace(material).is_some() {
                        return Err(format!("Line {}: duplicate surface", line + 2));
                    }
                }
                _ => return Err(format!("Line {}: unknown or malformed record", line + 2)),
            }
        }
        if !has_spawn {
            return Err("Map is missing a spawn".into());
        }
        level.validate(textures.len())?;
        Ok(level)
    }

    pub fn load(path: &Path, textures: &[Texture]) -> Result<Self, String> {
        let source =
            std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::decode(&source, textures)
    }

    pub fn save(&self, path: &Path, textures: &[Texture]) -> Result<(), String> {
        use std::io::Write;
        let source = self.encode(textures)?;
        // Create a sibling file exclusively, then rename to keep a failed write from
        // truncating the user's previous map. Never clobber an existing temp file.
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let temp = path.with_extension("bella-saving");
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| format!("{}: {e}", temp.display()))?;
        let result = (|| -> std::io::Result<()> {
            file.write_all(source.as_bytes())?;
            file.sync_all()?;
            std::fs::rename(&temp, path)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result.map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn build_scene(&self, texture_count: usize) -> Scene {
        let mut scene = Scene {
            repeat: false,
            batches: (0..texture_count)
                .map(|_| Mesh { tris: Vec::new() })
                .collect(),
        };
        for (i, cell) in self.cells.iter().enumerate() {
            let x = (i % GRID) as f32 * TILE;
            let z = (i / GRID) as f32 * TILE;
            let p = |dx, y, dz| Vec3::point(x + dx, y, z + dz);
            if let Some(texture) = cell.floor.filter(|_| cell.wall.is_none()) {
                // Upward-facing floor.
                quad(
                    &mut scene.batches[texture],
                    [
                        p(0.0, 0.0, 0.0),
                        p(0.0, 0.0, TILE),
                        p(TILE, 0.0, TILE),
                        p(TILE, 0.0, 0.0),
                    ],
                );
            }
            if let Some(texture) = cell.wall {
                let mesh = &mut scene.batches[texture];
                let h = WALL_HEIGHT;
                // Outward-facing solid blocks, including their tops. No bottom is visible.
                if i < GRID || self.cells[i - GRID].wall.is_none() {
                    quad(
                        mesh,
                        [
                            p(0.0, 0.0, 0.0),
                            p(0.0, h, 0.0),
                            p(TILE, h, 0.0),
                            p(TILE, 0.0, 0.0),
                        ],
                    );
                }
                if i / GRID == GRID - 1 || self.cells[i + GRID].wall.is_none() {
                    quad(
                        mesh,
                        [
                            p(TILE, 0.0, TILE),
                            p(TILE, h, TILE),
                            p(0.0, h, TILE),
                            p(0.0, 0.0, TILE),
                        ],
                    );
                }
                if i % GRID == 0 || self.cells[i - 1].wall.is_none() {
                    quad(
                        mesh,
                        [
                            p(0.0, 0.0, TILE),
                            p(0.0, h, TILE),
                            p(0.0, h, 0.0),
                            p(0.0, 0.0, 0.0),
                        ],
                    );
                }
                if i % GRID == GRID - 1 || self.cells[i + 1].wall.is_none() {
                    quad(
                        mesh,
                        [
                            p(TILE, 0.0, 0.0),
                            p(TILE, h, 0.0),
                            p(TILE, h, TILE),
                            p(TILE, 0.0, TILE),
                        ],
                    );
                }
                quad(
                    mesh,
                    [
                        p(0.0, h, 0.0),
                        p(0.0, h, TILE),
                        p(TILE, h, TILE),
                        p(TILE, h, 0.0),
                    ],
                );
            }
        }
        scene
    }
}

fn quad(mesh: &mut Mesh, p: [Vec3; 4]) {
    let uv = [
        Vec2 {
            u: 0.0,
            v: 1.0,
            w: 1.0,
        },
        Vec2 {
            u: 0.0,
            v: 0.0,
            w: 1.0,
        },
        Vec2 {
            u: 1.0,
            v: 0.0,
            w: 1.0,
        },
        Vec2 {
            u: 1.0,
            v: 1.0,
            w: 1.0,
        },
    ];
    for indices in [[0, 1, 2], [0, 2, 3]] {
        mesh.tris.push(Triangle {
            p: indices.map(|i| p[i]),
            uv: indices.map(|i| uv[i]),
            ..Triangle::default()
        });
    }
}
