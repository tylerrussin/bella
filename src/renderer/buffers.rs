#[derive(Debug, PartialEq, Eq)]
pub enum LayoutError {
    ZeroExtent,
    Overflow,
    FrameLength,
    DepthLength,
    TextureLength,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extent {
    width: u32,
    height: u32,
    pixels: usize,
}

impl Default for Extent {
    fn default() -> Self {
        Self::new(800, 600).expect("valid internal demo extent")
    }
}

impl Extent {
    pub fn new(width: u32, height: u32) -> Result<Self, LayoutError> {
        if width == 0 || height == 0 {
            return Err(LayoutError::ZeroExtent);
        }
        let pixels = (width as usize)
            .checked_mul(height as usize)
            .ok_or(LayoutError::Overflow)?;
        // Both RGBA8 and f32 depth need four bytes per pixel in a single slice.
        if pixels
            .checked_mul(4)
            .is_none_or(|bytes| bytes > isize::MAX as usize)
        {
            return Err(LayoutError::Overflow);
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn dimensions(self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn height_over_width(self) -> f32 {
        self.height as f32 / self.width as f32
    }

    pub fn pixels(self) -> usize {
        self.pixels
    }
}

pub struct RenderTarget<'a> {
    extent: Extent,
    frame: &'a mut [u8],
    depth: &'a mut [f32],
}

impl<'a> RenderTarget<'a> {
    pub fn new(
        extent: Extent,
        frame: &'a mut [u8],
        depth: &'a mut [f32],
    ) -> Result<Self, LayoutError> {
        if frame.len() != extent.pixels * 4 {
            return Err(LayoutError::FrameLength);
        }
        if depth.len() != extent.pixels {
            return Err(LayoutError::DepthLength);
        }
        Ok(Self {
            extent,
            frame,
            depth,
        })
    }

    pub fn clear(&mut self) {
        for pixel in self.frame.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[0, 0, 0, 255]);
        }
        self.depth.fill(f32::INFINITY);
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.extent.dimensions()
    }

    pub(super) fn buffers(&mut self) -> (&mut [u8], &mut [f32]) {
        (self.frame, self.depth)
    }
}

#[derive(Clone, Copy)]
pub struct TextureView<'a> {
    extent: Extent,
    pixels: &'a [u8],
    repeat: bool,
}

impl<'a> TextureView<'a> {
    pub fn new(width: u32, height: u32, pixels: &'a [u8]) -> Result<Self, LayoutError> {
        let extent = Extent::new(width, height)?;
        if pixels.len() != extent.pixels * 4 {
            return Err(LayoutError::TextureLength);
        }
        Ok(Self {
            extent,
            pixels,
            repeat: false,
        })
    }

    pub fn repeating(mut self) -> Self {
        self.repeat = true;
        self
    }

    pub(super) fn sample(self, u: f32, v: f32) -> (f32, f32, f32) {
        let (width, height) = self.extent.dimensions();
        // Clamp integer indices too, since large edge coordinates can round up in f32.
        let coord = |value: f32, size: u32| {
            if self.repeat {
                ((value.rem_euclid(1.0) * size as f32) as usize).min(size as usize - 1)
            } else {
                ((value.clamp(0.0, 1.0) * (size - 1) as f32) as usize).min(size as usize - 1)
            }
        };
        let i = (coord(v, height) * width as usize + coord(u, width)) * 4;
        (
            self.pixels[i] as f32,
            self.pixels[i + 1] as f32,
            self.pixels[i + 2] as f32,
        )
    }
}

#[cfg(test)]
mod brush_sampling_tests {
    use super::*;
    #[test]
    fn brush_repeat_samples_negative_and_large_uvs_without_changing_clamped_reference() {
        let pixels = [10, 0, 0, 255, 20, 0, 0, 255];
        let view = TextureView::new(2, 1, &pixels).unwrap();
        assert_eq!(view.sample(2.1, 0.).0, 20.);
        assert_eq!(view.repeating().sample(2.1, 0.).0, 10.);
        assert_eq!(view.repeating().sample(-0.1, 0.).0, 20.);
        assert_eq!(view.repeating().sample(1., 0.).0, 10.);
    }
}
