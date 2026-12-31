//! Shared world-space scene rendering for the editor preview and game.
use std::path::Path;

use crate::camera::Camera;
use crate::geometry::Mesh;
use crate::math::mat4::identity;
use crate::renderer::render_mesh;

pub struct Texture {
    pub name: String,
    pub image: crate::loader::texture::Texture,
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
        let name = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if name.chars().any(char::is_whitespace) {
            return Err(format!("Texture paths must not contain whitespace: {name}"));
        }
        let image = crate::loader::texture::load_texture(&path).map_err(|e| e.to_string())?;
        // Decode through the shared bounded loader, then retain compact editor/runtime textures.
        let (w, h) = image.dimensions();
        let image = if w > 256 || h > 256 {
            let rgba = image::RgbaImage::from_raw(w, h, image.pixels().to_vec()).unwrap();
            let thumb = image::imageops::thumbnail(&rgba, 256, 256);
            crate::loader::texture::Texture::from_rgba8(
                &path,
                thumb.width(),
                thumb.height(),
                thumb.into_raw(),
            )
            .map_err(|e| e.to_string())?
        } else {
            image
        };
        textures.push(Texture { name, image });
    }
    if textures.is_empty() {
        return Err(format!("No PNG textures found in {}", root.display()));
    }
    Ok(textures)
}

pub struct Scene {
    pub repeat: bool,
    /// One mesh per texture. All batches use the same transform and depth buffer.
    pub batches: Vec<Mesh>,
}

impl Scene {
    pub fn render(
        &self,
        textures: &[Texture],
        camera: &Camera,
        projection: &crate::math::mat4::Projection,
        target: &mut crate::renderer::RenderTarget<'_>,
    ) -> Result<(), crate::renderer::LayoutError> {
        let world = identity();
        for (mesh, texture) in self.batches.iter().zip(textures) {
            let (w, h) = texture.image.dimensions();
            let view = crate::renderer::TextureView::new(w, h, texture.image.pixels())?;
            let view = if self.repeat { view.repeating() } else { view };
            render_mesh(
                target,
                mesh,
                camera.position,
                camera.look_direction(),
                projection,
                &world,
                view,
            );
        }
        Ok(())
    }
}
