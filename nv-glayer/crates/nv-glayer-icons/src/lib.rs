use std::collections::HashMap;

use vexa_core::{
    BoxStyle, CheckboxSkin, Color, Constraints, EdgeInsets, InteractionState, PaintCtx, Rect,
    Size, TextureId, Widget,
};

#[derive(Clone, Copy, Debug)]
pub struct IconHandle
{
    pub texture: TextureId,
    pub uv: Rect,
    pub size: Size,
}

pub struct IconAtlas
{
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub version: u64,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
}

impl IconAtlas
{
    fn new(size: u32) -> Self
    {
        let size = size.max(64);
        Self {
            width: size,
            height: size,
            pixels: vec![0; (size * size * 4) as usize],
            version: 0,
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
        }
    }

    fn allocate(&mut self, width: u32, height: u32, rgba: &[u8]) -> Option<Rect>
    {
        const PADDING: u32 = 2;
        if width == 0
            || height == 0
            || width + PADDING * 2 > self.width
            || height + PADDING * 2 > self.height
        {
            return None;
        }
        let padded_width = width + PADDING * 2;
        let padded_height = height + PADDING * 2;
        if self.cursor_x + padded_width > self.width
        {
            self.cursor_x = 0;
            self.cursor_y += self.row_height + 1;
            self.row_height = 0;
        }
        if self.cursor_y + padded_height > self.height
        {
            return None;
        }
        let x = self.cursor_x + PADDING;
        let y = self.cursor_y + PADDING;
        self.cursor_x += padded_width + 1;
        self.row_height = self.row_height.max(padded_height);

        for row in 0..height
        {
            let source = (row * width * 4) as usize;
            let destination = (((y + row) * self.width + x) * 4) as usize;
            let length = (width * 4) as usize;
            self.pixels[destination..destination + length]
                .copy_from_slice(&rgba[source..source + length]);
        }
        self.version += 1;

        Some(Rect::from_xywh(
            (x as f32 + 0.5) / self.width as f32,
            (y as f32 + 0.5) / self.height as f32,
            (width as f32 - 1.0) / self.width as f32,
            (height as f32 - 1.0) / self.height as f32,
        ))
    }
}

#[derive(Debug)]
pub enum IconError
{
    Io(std::io::Error),
    Image(image::ImageError),
    Svg(String),
    InvalidData,
    AtlasFull,
}

impl std::fmt::Display for IconError
{
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        match self
        {
            Self::Io(error) => write!(formatter, "icon io error: {error}"),
            Self::Image(error) => write!(formatter, "icon image error: {error}"),
            Self::Svg(error) => write!(formatter, "icon svg error: {error}"),
            Self::InvalidData => write!(formatter, "icon rgba data does not match its size"),
            Self::AtlasFull => write!(formatter, "icon atlas is full"),
        }
    }
}

impl std::error::Error for IconError {}

impl From<std::io::Error> for IconError
{
    fn from(error: std::io::Error) -> Self
    {
        Self::Io(error)
    }
}

pub type IconResult<T> = Result<T, IconError>;

fn unpremultiply(data: &mut [u8])
{
    for pixel in data.chunks_exact_mut(4)
    {
        let alpha = pixel[3] as u32;
        if alpha > 0 && alpha < 255
        {
            pixel[0] = ((pixel[0] as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
            pixel[1] = ((pixel[1] as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
            pixel[2] = ((pixel[2] as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
        }
    }
}

pub struct IconLibrary
{
    atlas: IconAtlas,
    icons: HashMap<String, IconHandle>,
}

impl IconLibrary
{
    pub fn new(atlas_size: u32) -> Self
    {
        Self {
            atlas: IconAtlas::new(atlas_size),
            icons: HashMap::new(),
        }
    }

    pub fn insert_rgba(
        &mut self,
        name: impl Into<String>,
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    ) -> IconResult<IconHandle>
    {
        let name = name.into();
        if let Some(icon) = self.icons.get(&name)
        {
            return Ok(*icon);
        }
        if rgba.len() != (width * height * 4) as usize
        {
            return Err(IconError::InvalidData);
        }
        let uv = self
            .atlas
            .allocate(width, height, &rgba)
            .ok_or(IconError::AtlasFull)?;
        let icon = IconHandle {
            texture: TextureId::ICON_ATLAS,
            uv,
            size: Size::new(width as f32, height as f32),
        };
        self.icons.insert(name, icon);
        Ok(icon)
    }

    pub fn load_bytes(&mut self, name: impl Into<String>, bytes: &[u8]) -> IconResult<IconHandle>
    {
        let image = image::load_from_memory(bytes).map_err(IconError::Image)?;
        let rgba = image.to_rgba8();
        self.insert_rgba(name, rgba.width(), rgba.height(), rgba.into_raw())
    }

    pub fn load_file(
        &mut self,
        name: impl Into<String>,
        path: impl AsRef<std::path::Path>,
    ) -> IconResult<IconHandle>
    {
        let bytes = std::fs::read(path)?;
        self.load_bytes(name, &bytes)
    }

    pub fn load_svg(
        &mut self,
        name: impl Into<String>,
        svg: &str,
        size: u32,
    ) -> IconResult<IconHandle>
    {
        let svg = svg.replace("currentColor", "#FFFFFF");
        let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default())
            .map_err(|error| IconError::Svg(error.to_string()))?;
        let source = tree.size();
        let scale = size as f32 / source.width().max(source.height());
        let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size)
            .ok_or(IconError::AtlasFull)?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let mut rgba = pixmap.data().to_vec();
        unpremultiply(&mut rgba);
        self.insert_rgba(name, size, size, rgba)
    }

    pub fn get(&self, name: &str) -> Option<IconHandle>
    {
        self.icons.get(name).copied()
    }

    pub fn atlas(&self) -> &IconAtlas
    {
        &self.atlas
    }

    pub fn version(&self) -> u64
    {
        self.atlas.version
    }

    pub fn len(&self) -> usize
    {
        self.icons.len()
    }

    pub fn is_empty(&self) -> bool
    {
        self.icons.is_empty()
    }
}

#[derive(Clone)]
pub struct IconCheckboxSkin
{
    pub radius: f32,
    pub border_width: f32,
    pub idle_fill: Color,
    pub idle_border: Color,
    pub hover_border: Color,
    pub checked_fill: Color,
    pub checked_border: Color,
    pub check: IconHandle,
    pub check_inset: f32,
    pub check_tint: Color,
}

impl IconCheckboxSkin
{
    pub fn new(check: IconHandle) -> Self
    {
        Self {
            radius: 0.0,
            border_width: 1.0,
            idle_fill: Color::WHITE,
            idle_border: Color::hex_rgb(0x999999),
            hover_border: Color::BLACK,
            checked_fill: Color::BLACK,
            checked_border: Color::BLACK,
            check,
            check_inset: 5.0,
            check_tint: Color::WHITE,
        }
    }

    pub fn check_inset(mut self, inset: f32) -> Self
    {
        self.check_inset = inset;
        self
    }
}

impl CheckboxSkin for IconCheckboxSkin
{
    fn paint(&self, rect: Rect, state: InteractionState, checked: bool, ctx: &mut PaintCtx<'_>)
    {
        let hovered = matches!(state, InteractionState::Hovered | InteractionState::Pressed);
        let border = if checked
        {
            self.checked_border
        }
        else if hovered
        {
            self.hover_border
        }
        else
        {
            self.idle_border
        };
        let fill = if checked
        {
            self.checked_fill
        }
        else
        {
            self.idle_fill
        };
        ctx.rect(
            rect,
            BoxStyle::rounded(fill, self.radius).border(self.border_width, border),
        );
        if checked
        {
            let icon = rect.inset(EdgeInsets::all(self.check_inset));
            ctx.image(
                icon,
                self.check.uv,
                self.check.texture,
                self.check_tint,
                0.0,
            );
        }
    }
}

pub struct Icon
{
    pub handle: IconHandle,
    pub tint: Color,
    pub size: Option<Size>,
}

impl Icon
{
    pub fn new(handle: IconHandle) -> Self
    {
        Self {
            handle,
            tint: Color::WHITE,
            size: None,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self
    {
        self.size = Some(Size::new(width, height));
        self
    }

    pub fn tint(mut self, tint: Color) -> Self
    {
        self.tint = tint;
        self
    }
}

impl Widget for Icon
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(self.size.unwrap_or(self.handle.size))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.image(
            rect,
            self.handle.uv,
            self.handle.texture,
            self.tint,
            0.0,
        );
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use std::io::Cursor;

    #[test]
    fn rgba_icon_is_packed()
    {
        let mut library = IconLibrary::new(64);
        let rgba = vec![255; 8 * 8 * 4];
        let icon = library.insert_rgba("square", 8, 8, rgba).unwrap();
        assert_eq!(icon.size, Size::new(8.0, 8.0));
        assert_eq!(library.version(), 1);
        assert!(icon.uv.max.x <= 1.0);
        assert!(icon.uv.max.y <= 1.0);
    }

    #[test]
    fn png_icon_loads()
    {
        let image = image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]));
        let mut bytes = Vec::new();
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
            .unwrap();
        let mut library = IconLibrary::new(64);
        let icon = library.load_bytes("red", &bytes).unwrap();
        assert_eq!(icon.size, Size::new(4.0, 4.0));
    }

    #[test]
    fn duplicate_names_return_the_same_handle()
    {
        let mut library = IconLibrary::new(64);
        let rgba = vec![255; 4 * 4 * 4];
        let first = library.insert_rgba("same", 4, 4, rgba.clone()).unwrap();
        let second = library.insert_rgba("same", 4, 4, rgba).unwrap();
        assert_eq!(first.uv, second.uv);
        assert_eq!(library.len(), 1);
    }
}