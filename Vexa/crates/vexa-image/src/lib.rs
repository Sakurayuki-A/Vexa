use std::collections::HashMap;
use std::path::Path;

use vexa_core::{Size, TextureId};

pub const FIRST_TEXTURE_ID: u32 = 100;

#[derive(Clone, Debug, PartialEq)]
pub struct ImageHandle
{
    pub name: String,
    pub texture: TextureId,
    pub size: Size,
}

#[derive(Clone, Debug)]
pub struct PendingImage
{
    pub texture: TextureId,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub struct ImageLibrary
{
    images: HashMap<String, ImageHandle>,
    pending: Vec<PendingImage>,
    next_id: u32,
    version: u64,
}

impl Default for ImageLibrary
{
    fn default() -> Self
    {
        Self::new()
    }
}

impl ImageLibrary
{
    pub fn new() -> Self
    {
        Self {
            images: HashMap::new(),
            pending: Vec::new(),
            next_id: FIRST_TEXTURE_ID,
            version: 0,
        }
    }

    pub fn insert_rgba(
        &mut self,
        name: impl Into<String>,
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    ) -> Result<ImageHandle, ImageError>
    {
        let name = name.into();
        if let Some(handle) = self.images.get(&name)
        {
            return Ok(handle.clone());
        }
        if width == 0 || height == 0
        {
            return Err(ImageError::InvalidSize);
        }
        let expected = width as usize * height as usize * 4;
        if rgba.len() != expected
        {
            return Err(ImageError::InvalidLength {
                expected,
                actual: rgba.len(),
            });
        }
        let texture = TextureId::new(self.next_id);
        self.next_id += 1;
        let handle = ImageHandle {
            name: name.clone(),
            texture,
            size: Size::new(width as f32, height as f32),
        };
        self.pending.push(PendingImage {
            texture,
            width,
            height,
            rgba,
        });
        self.version += 1;
        self.images.insert(name, handle.clone());
        Ok(handle)
    }

    pub fn load_bytes(
        &mut self,
        name: impl Into<String>,
        bytes: &[u8],
    ) -> Result<ImageHandle, ImageError>
    {
        let name = name.into();
        if let Some(handle) = self.images.get(&name)
        {
            return Ok(handle.clone());
        }
        let image = image::load_from_memory(bytes).map_err(ImageError::Decode)?;
        let rgba = image.to_rgba8();
        let width = rgba.width();
        let height = rgba.height();
        self.insert_rgba(name, width, height, rgba.into_raw())
    }

    pub fn load_file(
        &mut self,
        name: impl Into<String>,
        path: impl AsRef<Path>,
    ) -> Result<ImageHandle, ImageError>
    {
        let bytes = std::fs::read(path)?;
        self.load_bytes(name, &bytes)
    }

    pub fn get(&self, name: &str) -> Option<ImageHandle>
    {
        self.images.get(name).cloned()
    }

    pub fn drain_pending(&mut self) -> Vec<PendingImage>
    {
        std::mem::take(&mut self.pending)
    }

    pub fn version(&self) -> u64
    {
        self.version
    }

    pub fn len(&self) -> usize
    {
        self.images.len()
    }

    pub fn is_empty(&self) -> bool
    {
        self.images.is_empty()
    }
}

#[derive(Debug)]
pub enum ImageError
{
    Io(std::io::Error),
    Decode(image::ImageError),
    InvalidSize,
    InvalidLength { expected: usize, actual: usize },
}

impl std::fmt::Display for ImageError
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        match self
        {
            Self::Io(error) => write!(f, "image io error: {error}"),
            Self::Decode(error) => write!(f, "image decode error: {error}"),
            Self::InvalidSize => write!(f, "image size must be non-zero"),
            Self::InvalidLength { expected, actual } => {
                write!(
                    f,
                    "image rgba length mismatch: expected {expected}, got {actual}"
                )
            }
        }
    }
}

impl std::error::Error for ImageError
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)>
    {
        match self
        {
            Self::Io(error) => Some(error),
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for ImageError
{
    fn from(error: std::io::Error) -> Self
    {
        Self::Io(error)
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn assigns_sequential_texture_ids()
    {
        let mut library = ImageLibrary::new();
        let first = library
            .insert_rgba("first", 1, 1, vec![255, 255, 255, 255])
            .unwrap();
        let second = library
            .insert_rgba("second", 2, 1, vec![255; 8])
            .unwrap();

        assert_eq!(first.texture, TextureId::new(FIRST_TEXTURE_ID));
        assert_eq!(second.texture, TextureId::new(FIRST_TEXTURE_ID + 1));
        assert_eq!(library.len(), 2);
    }

    #[test]
    fn duplicate_name_reuses_handle()
    {
        let mut library = ImageLibrary::new();
        let first = library
            .insert_rgba("icon", 1, 1, vec![255, 255, 255, 255])
            .unwrap();
        let second = library
            .insert_rgba("icon", 1, 1, vec![0, 0, 0, 255])
            .unwrap();

        assert_eq!(first, second);
        assert_eq!(library.drain_pending().len(), 1);
    }

    #[test]
    fn drain_pending_clears_queue_but_keeps_version()
    {
        let mut library = ImageLibrary::new();
        library
            .insert_rgba("a", 1, 1, vec![255, 255, 255, 255])
            .unwrap();
        let version = library.version();

        assert_eq!(library.drain_pending().len(), 1);
        assert!(library.drain_pending().is_empty());
        assert_eq!(library.version(), version);
    }

    #[test]
    fn rejects_invalid_rgba_length()
    {
        let mut library = ImageLibrary::new();
        let error = library
            .insert_rgba("bad", 2, 2, vec![0; 3])
            .unwrap_err();

        assert!(matches!(
            error,
            ImageError::InvalidLength {
                expected: 16,
                actual: 3
            }
        ));
    }

    #[test]
    fn loads_png_bytes()
    {
        let source = image::RgbaImage::from_pixel(2, 3, image::Rgba([10, 20, 30, 255]));
        let mut bytes = Vec::new();
        source
            .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
            .unwrap();

        let mut library = ImageLibrary::new();
        let handle = library.load_bytes("png", &bytes).unwrap();

        assert_eq!(handle.size, Size::new(2.0, 3.0));
        let pending = library.drain_pending();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].width, 2);
        assert_eq!(pending[0].height, 3);
    }
}