mod buffers;
pub use buffers::{Extent, LayoutError, RenderTarget, TextureView};
pub mod rasterizer;
pub mod clipping;
pub mod lighting;
pub mod renderer;

pub use rasterizer::fill_triangle;
pub use clipping::triangle_clip_against_plane;
pub use lighting::calculate_lighting;
pub use renderer::{render_mesh, render_mesh_with_count};
