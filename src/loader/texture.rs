use std::fmt;
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageDecoder, ImageReader, Limits};

pub const MAX_TEXTURE_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_TEXTURE_DIMENSION: u32 = 4096;
pub const MAX_TEXTURE_RGBA_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_TEXTURE_DECODE_BYTES: u64 = 128 * 1024 * 1024;

/// Owned, validated row-major RGBA8. Dimensions and pixels cannot be mutated separately.
#[derive(Debug)]
pub struct Texture {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

#[derive(Debug)]
pub struct TextureError {
    pub path: PathBuf,
    pub kind: TextureErrorKind,
}

#[derive(Debug)]
pub enum TextureErrorKind {
    Io {
        operation: &'static str,
        source: io::Error,
    },
    Decode(image::ImageError),
    ZeroDimension,
    SizeOverflow,
    TooLarge {
        stage: &'static str,
        limit: u64,
    },
    InvalidStorage {
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for TextureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "texture {}: ", self.path.display())?;
        match &self.kind {
            TextureErrorKind::Io { operation, source } => {
                write!(f, "{operation}: {source}; check the path and read access")
            }
            TextureErrorKind::Decode(source) => write!(
                f,
                "decode: {source}; re-export a valid image within the documented texture limits"
            ),
            TextureErrorKind::ZeroDimension => write!(
                f,
                "width and height must be nonzero; re-export a nonempty image"
            ),
            TextureErrorKind::SizeOverflow => write!(
                f,
                "RGBA byte count overflows addressable storage; use a smaller image"
            ),
            TextureErrorKind::TooLarge { stage, limit } => write!(
                f,
                "{stage} exceeds limit {limit}; use a smaller image (no automatic resizing)"
            ),
            TextureErrorKind::InvalidStorage { expected, actual } => write!(
                f,
                "expected {expected} RGBA bytes, got {actual}; supply exactly width * height * 4 bytes"
            ),
        }
    }
}

impl std::error::Error for TextureError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            TextureErrorKind::Io { source, .. } => Some(source),
            TextureErrorKind::Decode(source) => Some(source),
            _ => None,
        }
    }
}

impl Texture {
    pub fn from_rgba8(
        path: impl AsRef<Path>,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> Result<Self, TextureError> {
        let path = path.as_ref();
        let expected = checked_rgba_len(path, width, height)?;
        if pixels.len() != expected {
            return Err(TextureError {
                path: path.to_owned(),
                kind: TextureErrorKind::InvalidStorage {
                    expected,
                    actual: pixels.len(),
                },
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    // Retain the existing renderer's immutable Vec borrowing API.
    pub fn pixels(&self) -> &Vec<u8> {
        &self.pixels
    }
}

/// Validate synthetic dimensions without allocating, as well as decoder dimensions.
pub fn checked_rgba_len(
    path: impl AsRef<Path>,
    width: u32,
    height: u32,
) -> Result<usize, TextureError> {
    let error = |kind| TextureError {
        path: path.as_ref().to_owned(),
        kind,
    };
    if width == 0 || height == 0 {
        return Err(error(TextureErrorKind::ZeroDimension));
    }
    let len = usize::try_from(width)
        .ok()
        .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| error(TextureErrorKind::SizeOverflow))?;
    if width > MAX_TEXTURE_DIMENSION || height > MAX_TEXTURE_DIMENSION {
        return Err(error(TextureErrorKind::TooLarge {
            stage: "width/height",
            limit: MAX_TEXTURE_DIMENSION as u64,
        }));
    }
    if len > MAX_TEXTURE_RGBA_BYTES {
        return Err(error(TextureErrorKind::TooLarge {
            stage: "RGBA storage bytes",
            limit: MAX_TEXTURE_RGBA_BYTES as u64,
        }));
    }
    Ok(len)
}

pub fn load_texture(path: impl AsRef<Path>) -> Result<Texture, TextureError> {
    let path = path.as_ref();
    let file = std::fs::File::open(path).map_err(|source| TextureError {
        path: path.to_owned(),
        kind: TextureErrorKind::Io {
            operation: "open",
            source,
        },
    })?;
    decode_texture(file, path)
}

/// Bound encoded input before decoding. The reader seam permits deterministic I/O tests.
pub fn decode_texture(reader: impl Read, path: impl AsRef<Path>) -> Result<Texture, TextureError> {
    let path = path.as_ref();
    let error = |kind| TextureError {
        path: path.to_owned(),
        kind,
    };
    let mut bytes = Vec::new();
    reader
        .take((MAX_TEXTURE_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|source| {
            error(TextureErrorKind::Io {
                operation: "read",
                source,
            })
        })?;
    if bytes.len() > MAX_TEXTURE_INPUT_BYTES {
        return Err(error(TextureErrorKind::TooLarge {
            stage: "encoded input bytes",
            limit: MAX_TEXTURE_INPUT_BYTES as u64,
        }));
    }
    let mut reader = ImageReader::new(Cursor::new(bytes));
    if let Ok(format) = image::ImageFormat::from_path(path) {
        reader.set_format(format);
    }
    let mut reader = reader.with_guessed_format().map_err(|source| {
        error(TextureErrorKind::Io {
            operation: "detect format",
            source,
        })
    })?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_TEXTURE_DIMENSION);
    limits.max_image_height = Some(MAX_TEXTURE_DIMENSION);
    limits.max_alloc = Some(MAX_TEXTURE_DECODE_BYTES);
    reader.limits(limits.clone());
    let mut decoder = reader
        .into_decoder()
        .map_err(|source| error(TextureErrorKind::Decode(source)))?;
    let (width, height) = decoder.dimensions();
    checked_rgba_len(path, width, height)?;
    // Reserve native output separately, before from_decoder allocates it. The
    // remaining budget goes to codec workspace, where supported by the codec.
    limits
        .reserve(decoder.total_bytes())
        .map_err(|source| error(TextureErrorKind::Decode(source)))?;
    decoder
        .set_limits(limits)
        .map_err(|source| error(TextureErrorKind::Decode(source)))?;
    let image = DynamicImage::from_decoder(decoder)
        .map_err(|source| error(TextureErrorKind::Decode(source)))?;
    Texture::from_rgba8(path, width, height, image.into_rgba8().into_raw())
}
