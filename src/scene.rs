//! Shared world-space scene rendering for the editor preview and game.
use std::path::Path;

use crate::camera::Camera;
use crate::geometry::Mesh;
use crate::math::mat4::{Mat4x4, identity};
use crate::renderer::{renderer::render_mesh, reset_screen};

pub struct Texture {
    /// Stable path relative to the texture pack root, used in map files.
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub fn load_textures(root: &Path) -> Result<Vec<Texture>, String> {
    fn collect(dir: &Path, paths: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
        for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            // Do not recurse into symlinks.
            let kind = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if kind.is_dir() {
                collect(&path, paths)?;
            } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "png") {
                paths.push(path);
            }
        }
        Ok(())
    }
    let mut paths = Vec::new();
    collect(root, &mut paths)?;
    paths.sort();
    let mut textures = Vec::new();
    for path in paths {
        let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
        if name.chars().any(char::is_whitespace) {
            return Err(format!("Texture paths must not contain whitespace: {name}"));
        }
        let image = image::open(&path).map_err(|e| format!("{}: {e}", path.display()))?.to_rgba8();
        // Bound runtime memory and keep nearest-neighbor sampling for this prototype.
        // The source assets remain unchanged on disk.
        let scale = (256.0 / image.width() as f32).min(256.0 / image.height() as f32).min(1.0);
        let image = image::imageops::resize(
            &image,
            (image.width() as f32 * scale).max(1.0) as u32,
            (image.height() as f32 * scale).max(1.0) as u32,
            image::imageops::FilterType::Nearest,
        );
        textures.push(Texture { name, width: image.width(), height: image.height(), pixels: image.into_raw() });
    }
    if textures.is_empty() {
        return Err(format!("No PNG textures found in {}", root.display()));
    }
    Ok(textures)
}

pub struct Scene {
    /// One mesh per texture. All batches use the same transform and depth buffer.
    pub batches: Vec<Mesh>,
}

impl Scene {
    pub fn render(&self, textures: &[Texture], camera: &Camera, projection: &Mat4x4,
                  frame: &mut [u8], depth: &mut [f32], size: (u32, u32)) {
        reset_screen(frame);
        depth.fill(f32::INFINITY);
        let world = identity();
        for (mesh, texture) in self.batches.iter().zip(textures) {
            if mesh.tris.is_empty() { continue; }
            render_mesh(frame, depth, mesh, camera.position, camera.look_direction(),
                        projection, &world, size.0, size.1, &texture.pixels,
                        texture.width, texture.height);
        }
    }
}
