use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use cosmic_text::{
    Attrs, Buffer, CacheKey, FontSystem, Metrics, Shaping, SwashCache, SwashContent,
};
use vexa_core::{
    Align, BoxStyle, Color, Constraints, EdgeInsets, EventCtx, EventResponse, ImeEvent,
    InteractionState, Key, Modifiers, MouseButton, PaintCtx, Point, Rect, Size, TextBoxSkin,
    TextureId, UiEvent, Widget,
};

const ATLAS_SIZE: u32 = 1024;

mod clipboard;
mod combo;
mod dialog;
mod list;
mod menu;
mod spin;
mod tabbar;
mod toast;
mod tooltip;
mod treeview;

pub use cosmic_text::Weight;
pub use combo::{ComboBox, ComboBoxSkin, PrimitiveComboBoxSkin};
pub use dialog::{Dialog, DialogSkin, PrimitiveDialogSkin};
pub use list::{ListView, ListViewSkin, PrimitiveListViewSkin};
pub use menu::{MenuButton, MenuItem, MenuSkin, PopupMenu, PrimitiveMenuSkin};
pub use spin::{PrimitiveSpinBoxSkin, SpinBox, SpinBoxSkin};
pub use tabbar::{PrimitiveTabBarSkin, TabBar, TabBarSkin};
pub use toast::{PrimitiveToastSkin, ToastHost, ToastKind, ToastQueue, ToastSkin};
pub use tooltip::{PrimitiveTooltipSkin, Tooltip, TooltipPopup, TooltipSkin};
pub use treeview::{PrimitiveTreeViewSkin, TreeItem, TreeView, TreeViewSkin};

#[derive(Clone, Copy, Debug)]
pub struct TextQuad
{
    pub rect: Rect,
    pub uv: Rect,
}

#[derive(Clone, Copy, Debug)]
pub struct CursorPosition
{
    pub index: usize,
    pub x: f32,
    pub y: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct LineMetric
{
    pub top: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Default)]
pub struct TextLayout
{
    pub size: Size,
    pub quads: Vec<TextQuad>,
    pub cursors: Vec<CursorPosition>,
    pub lines: Vec<LineMetric>,
}

#[derive(Clone, Copy, Debug)]
pub struct AtlasEntry
{
    pub uv: Rect,
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

pub struct GlyphAtlas
{
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub version: u64,
    entries: HashMap<CacheKey, AtlasEntry>,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
}

impl GlyphAtlas
{
    pub fn new(size: u32) -> Self
    {
        let size = size.max(64);
        Self {
            width: size,
            height: size,
            pixels: vec![0; (size * size * 4) as usize],
            version: 0,
            entries: HashMap::new(),
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
        }
    }

    pub fn entry(&self, key: &CacheKey) -> Option<&AtlasEntry>
    {
        self.entries.get(key)
    }

    fn reset(&mut self)
    {
        self.pixels.fill(0);
        self.entries.clear();
        self.cursor_x = 0;
        self.cursor_y = 0;
        self.row_height = 0;
        self.version += 1;
    }

    fn allocate(
        &mut self,
        font_system: &mut FontSystem,
        swash: &mut SwashCache,
        key: CacheKey,
    ) -> Option<AtlasEntry>
    {
        if let Some(entry) = self.entries.get(&key)
        {
            return Some(*entry);
        }

        let image = swash.get_image(font_system, key).as_ref()?;
        let width = image.placement.width;
        let height = image.placement.height;
        if width == 0 || height == 0
        {
            return None;
        }
        const PADDING: u32 = 2;
        if width + PADDING * 2 > self.width || height + PADDING * 2 > self.height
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
            self.reset();
        }
        if self.cursor_x + padded_width > self.width || self.cursor_y + padded_height > self.height
        {
            return None;
        }

        let x = self.cursor_x + PADDING;
        let y = self.cursor_y + PADDING;
        self.cursor_x += padded_width + 1;
        self.row_height = self.row_height.max(padded_height);

        self.blit(x, y, width, height, &image.data, image.content);

        let entry = AtlasEntry {
            uv: Rect::from_xywh(
                x as f32 / self.width as f32,
                y as f32 / self.height as f32,
                width as f32 / self.width as f32,
                height as f32 / self.height as f32,
            ),
            left: image.placement.left,
            top: image.placement.top,
            width,
            height,
        };
        self.entries.insert(key, entry);
        self.version += 1;
        Some(entry)
    }

    fn blit(&mut self, x: u32, y: u32, width: u32, height: u32, data: &[u8], content: SwashContent)
    {
        for row in 0..height
        {
            for column in 0..width
            {
                let index = (row * width + column) as usize;
                let destination = (((y + row) * self.width + (x + column)) * 4) as usize;
                let pixel = match content
                {
                    SwashContent::Mask => {
                        let alpha = data.get(index).copied().unwrap_or(0);
                        [255, 255, 255, alpha]
                    }
                    SwashContent::Color => {
                        let offset = index * 4;
                        [
                            data.get(offset).copied().unwrap_or(0),
                            data.get(offset + 1).copied().unwrap_or(0),
                            data.get(offset + 2).copied().unwrap_or(0),
                            data.get(offset + 3).copied().unwrap_or(0),
                        ]
                    }
                    SwashContent::SubpixelMask => {
                        let offset = index * 4;
                        let alpha = data.get(offset + 3).copied().unwrap_or(0);
                        [255, 255, 255, alpha]
                    }
                };
                if destination + 4 <= self.pixels.len()
                {
                    self.pixels[destination..destination + 4].copy_from_slice(&pixel);
                }
            }
        }
    }
}

pub struct TextSystem
{
    font_system: FontSystem,
    swash: SwashCache,
    atlas: GlyphAtlas,
}

impl TextSystem
{
    pub fn new() -> Self
    {
        Self {
            font_system: FontSystem::new(),
            swash: SwashCache::new(),
            atlas: GlyphAtlas::new(ATLAS_SIZE),
        }
    }

    pub fn atlas(&self) -> &GlyphAtlas
    {
        &self.atlas
    }

    pub fn atlas_version(&self) -> u64
    {
        self.atlas.version
    }

    pub fn layout(
        &mut self,
        text: &str,
        font_size: f32,
        max_width: Option<f32>,
        scale: f32,
    ) -> TextLayout
    {
        self.layout_weighted(text, font_size, max_width, scale, Weight::NORMAL)
    }

    pub fn layout_weighted(
        &mut self,
        text: &str,
        font_size: f32,
        max_width: Option<f32>,
        scale: f32,
        weight: Weight,
    ) -> TextLayout
    {
        let metrics = Metrics::new(font_size, font_size * 1.3);
        let TextSystem {
            font_system,
            swash,
            atlas,
        } = self;
        let mut buffer = Buffer::new(font_system, metrics);
        let mut buffer = buffer.borrow_with(font_system);
        buffer.set_size(max_width, None);
        buffer.set_text(text, &Attrs::new().weight(weight), Shaping::Advanced, None);

        let mut physical_glyphs = Vec::new();
        let mut cursors = Vec::new();
        let mut lines = Vec::new();
        let mut width = 0.0f32;
        let mut height = 0.0f32;
        let mut run_base = 0usize;
        for run in buffer.layout_runs()
        {
            height = height.max(run.line_top + run.line_height);
            lines.push(LineMetric {
                top: run.line_top,
                height: run.line_height,
            });
            let mut last_end = 0;
            let mut last_x = 0.0;
            for glyph in run.glyphs
            {
                width = width.max(glyph.x + glyph.w);
                cursors.push(CursorPosition {
                    index: run_base + glyph.start,
                    x: glyph.x,
                    y: run.line_top,
                    height: run.line_height,
                });
                last_end = glyph.end;
                last_x = glyph.x + glyph.w;
                physical_glyphs.push(glyph.physical((0.0, run.line_y * scale), scale));
            }
            cursors.push(CursorPosition {
                index: run_base + last_end,
                x: last_x,
                y: run.line_top,
                height: run.line_height,
            });
            run_base += run.text.len();
            if text.as_bytes().get(run_base) == Some(&b'\n')
            {
                run_base += 1;
            }
        }
        #[allow(clippy::drop_non_drop)]
        drop(buffer);

        let mut quads = Vec::with_capacity(physical_glyphs.len());
        for physical in physical_glyphs
        {
            let Some(entry) = atlas.allocate(font_system, swash, physical.cache_key)
            else
            {
                continue;
            };
            if entry.width == 0 || entry.height == 0
            {
                continue;
            }
            let x = (physical.x + entry.left) as f32 / scale;
            let y = (physical.y - entry.top) as f32 / scale;
            let quad_width = entry.width as f32 / scale;
            let quad_height = entry.height as f32 / scale;
            quads.push(TextQuad {
                rect: Rect::from_xywh(x, y, quad_width, quad_height),
                uv: entry.uv,
            });
        }

        TextLayout {
            size: Size::new(width, height),
            quads,
            cursors,
            lines,
        }
    }
}

impl Default for TextSystem
{
    fn default() -> Self
    {
        Self::new()
    }
}

pub fn global() -> &'static Mutex<TextSystem>
{
    static SYSTEM: OnceLock<Mutex<TextSystem>> = OnceLock::new();
    SYSTEM.get_or_init(|| Mutex::new(TextSystem::new()))
}

#[derive(PartialEq)]
struct LayoutKey
{
    text_hash: u64,
    font_bits: u32,
    width_bits: u32,
    scale_bits: u32,
    weight: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct TextOutline
{
    pub width: f32,
    pub color: Color,
}

#[derive(Clone, Copy, Debug)]
pub struct TextShadow
{
    pub offset: Point,
    pub color: Color,
}

pub struct TextBlock
{
    pub text: String,
    pub font_size: f32,
    pub color: Color,
    pub align: Align,
    pub scale: f32,
    pub weight: Weight,
    pub outline: Option<TextOutline>,
    pub shadow: Option<TextShadow>,
    cached: Option<TextLayout>,
    cached_key: Option<LayoutKey>,
}

impl TextBlock
{
    pub fn new(text: impl Into<String>, font_size: f32) -> Self
    {
        Self {
            text: text.into(),
            font_size,
            color: Color::WHITE,
            align: Align::Start,
            scale: 1.0,
            weight: Weight::NORMAL,
            outline: None,
            shadow: None,
            cached: None,
            cached_key: None,
        }
    }

    pub fn color(mut self, color: Color) -> Self
    {
        self.color = color;
        self
    }

    pub fn align(mut self, align: Align) -> Self
    {
        self.align = align;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self
    {
        self.scale = scale;
        self
    }

    pub fn weight(mut self, weight: Weight) -> Self
    {
        self.weight = weight;
        self
    }

    pub fn outline(mut self, width: f32, color: Color) -> Self
    {
        self.outline = Some(TextOutline {
            width: width.max(0.0),
            color,
        });
        self
    }

    pub fn shadow(mut self, offset: Point, color: Color) -> Self
    {
        self.shadow = Some(TextShadow { offset, color });
        self
    }

    pub fn set_text(&mut self, text: impl Into<String>)
    {
        self.text = text.into();
        self.cached_key = None;
    }

    pub fn set_color(&mut self, color: Color)
    {
        self.color = color;
    }

    pub fn layout(&self) -> Option<&TextLayout>
    {
        self.cached.as_ref()
    }
}

impl Widget for TextBlock
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let max_width = if constraints.has_bounded_width()
        {
            Some(constraints.max.width)
        }
        else
        {
            None
        };
        let key = LayoutKey {
            text_hash: hash_text(&self.text),
            font_bits: self.font_size.to_bits(),
            width_bits: max_width.map(f32::to_bits).unwrap_or(u32::MAX),
            scale_bits: self.scale.to_bits(),
            weight: self.weight.0,
        };
        if self.cached_key.as_ref() != Some(&key)
        {
            let layout = global()
                .lock()
                .expect("text system poisoned")
                .layout_weighted(
                    &self.text,
                    self.font_size,
                    max_width,
                    self.scale.max(0.1),
                    self.weight,
                );
            self.cached = Some(layout);
            self.cached_key = Some(key);
        }
        let size = self
            .cached
            .as_ref()
            .map(|layout| layout.size)
            .unwrap_or(Size::ZERO);
        constraints.constrain(size)
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let Some(layout) = &self.cached
        else
        {
            return;
        };
        let offset = Point::new(
            rect.min.x + self.align.offset(rect.width(), layout.size.width),
            rect.min.y + self.align.offset(rect.height(), layout.size.height),
        );

        if let Some(shadow) = self.shadow
        {
            let origin = Point::new(offset.x + shadow.offset.x, offset.y + shadow.offset.y);
            for quad in &layout.quads
            {
                ctx.image(
                    quad.rect.translate(origin),
                    quad.uv,
                    TextureId::GLYPH_ATLAS,
                    shadow.color,
                    0.0,
                );
            }
        }

        if let Some(outline) = self.outline
        {
            let width = outline.width.max(0.0);
            if width > 0.0
            {
                let layers = width.ceil() as usize;
                for layer in 1..=layers
                {
                    let radius = width * layer as f32 / layers as f32;
                    let diagonal = radius * 0.707_106_77;
                    let directions = [
                        (radius, 0.0),
                        (-radius, 0.0),
                        (0.0, radius),
                        (0.0, -radius),
                        (diagonal, diagonal),
                        (diagonal, -diagonal),
                        (-diagonal, diagonal),
                        (-diagonal, -diagonal),
                    ];
                    for quad in &layout.quads
                    {
                        for (dx, dy) in directions
                        {
                            ctx.image(
                                quad.rect.translate(Point::new(offset.x + dx, offset.y + dy)),
                                quad.uv,
                                TextureId::GLYPH_ATLAS,
                                outline.color,
                                0.0,
                            );
                        }
                    }
                }
            }
        }

        for quad in &layout.quads
        {
            ctx.image(
                quad.rect.translate(offset),
                quad.uv,
                TextureId::GLYPH_ATLAS,
                self.color,
                0.0,
            );
        }
    }

    fn poll(&mut self) -> bool
    {
        false
    }
}

#[derive(PartialEq)]
struct TextBoxKey
{
    display_hash: u64,
    placeholder_hash: u64,
    font_bits: u32,
    width_bits: u32,
    scale_bits: u32,
}

type TextCallback = Box<dyn FnMut(&str)>;

pub struct TextBox
{
    pub skin: Box<dyn TextBoxSkin>,
    pub text: String,
    pub placeholder: String,
    pub password: bool,
    pub multiline: bool,
    pub font_size: f32,
    pub width: f32,
    pub height: f32,
    pub padding: EdgeInsets,
    pub scale: f32,
    cursor: usize,
    selection_anchor: Option<usize>,
    scroll: Point,
    preedit: String,
    focused: bool,
    cursor_blink: f32,
    hovered: bool,
    pressed: bool,
    bounds: Rect,
    cached: Option<TextLayout>,
    placeholder_layout: Option<TextLayout>,
    cached_key: Option<TextBoxKey>,
    on_submit: Option<TextCallback>,
    on_change: Option<TextCallback>,
}

impl TextBox
{
    pub fn new(skin: impl TextBoxSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            text: String::new(),
            placeholder: String::new(),
            password: false,
            multiline: false,
            font_size: 14.0,
            width: 280.0,
            height: 36.0,
            padding: EdgeInsets::symmetric(10.0, 8.0),
            scale: 1.0,
            cursor: 0,
            selection_anchor: None,
            scroll: Point::ZERO,
            preedit: String::new(),
            focused: false,
            cursor_blink: 0.0,
            hovered: false,
            pressed: false,
            bounds: Rect::ZERO,
            cached: None,
            placeholder_layout: None,
            cached_key: None,
            on_submit: None,
            on_change: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self
    {
        self.placeholder = placeholder.into();
        self.cached_key = None;
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self
    {
        self.text = text.into();
        self.cursor = self.text.chars().count();
        self.selection_anchor = None;
        self.cached_key = None;
        self
    }

    pub fn password(mut self, password: bool) -> Self
    {
        self.password = password;
        self.cached_key = None;
        self
    }

    pub fn multiline(mut self, multiline: bool) -> Self
    {
        self.multiline = multiline;
        self
    }

    pub fn font_size(mut self, font_size: f32) -> Self
    {
        self.font_size = font_size;
        self.cached_key = None;
        self
    }

    pub fn width(mut self, width: f32) -> Self
    {
        self.width = width;
        self
    }

    pub fn height(mut self, height: f32) -> Self
    {
        self.height = height;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self
    {
        self.scale = scale;
        self.cached_key = None;
        self
    }

    pub fn on_submit(mut self, callback: impl FnMut(&str) + 'static) -> Self
    {
        self.on_submit = Some(Box::new(callback));
        self
    }

    pub fn on_change(mut self, callback: impl FnMut(&str) + 'static) -> Self
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn set_text(&mut self, text: impl Into<String>)
    {
        self.text = text.into();
        self.cursor = self.text.chars().count();
        self.selection_anchor = None;
        self.cursor_blink = 0.0;
        self.preedit.clear();
        self.cached_key = None;
    }

    pub fn text_value(&self) -> &str
    {
        &self.text
    }

    pub fn select(&mut self, start: usize, end: usize)
    {
        let length = self.text.chars().count();
        let start = start.min(length);
        let end = end.min(length);
        self.selection_anchor = Some(start);
        self.cursor = end;
        self.cursor_blink = 0.0;
        self.adjust_scroll();
    }

    pub fn selection(&self) -> Option<(usize, usize)>
    {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor
        {
            return None;
        }
        Some((anchor.min(self.cursor), anchor.max(self.cursor)))
    }

    fn selected_text(&self) -> Option<&str>
    {
        let (start, end) = self.selection()?;
        if self.password
        {
            return None;
        }
        let start = byte_of(&self.text, start);
        let end = byte_of(&self.text, end);
        Some(&self.text[start..end])
    }

    fn delete_selection(&mut self) -> bool
    {
        let Some((start, end)) = self.selection()
        else
        {
            return false;
        };
        let start_byte = byte_of(&self.text, start);
        let end_byte = byte_of(&self.text, end);
        self.text.replace_range(start_byte..end_byte, "");
        self.cursor = start;
        self.selection_anchor = None;
        self.cached_key = None;
        self.notify_change();
        true
    }

    fn move_cursor(&mut self, cursor: usize, extend: bool)
    {
        let length = self.text.chars().count();
        let target = cursor.min(length);
        if extend
        {
            if self.selection_anchor.is_none()
            {
                self.selection_anchor = Some(self.cursor);
            }
        }
        else
        {
            self.selection_anchor = None;
        }
        self.cursor = target;
        self.adjust_scroll();
    }

    fn select_all(&mut self)
    {
        self.selection_anchor = Some(0);
        self.cursor = self.text.chars().count();
        self.adjust_scroll();
    }

    fn copy_selection(&mut self) -> bool
    {
        let Some(text) = self.selected_text()
        else
        {
            return false;
        };
        if text.is_empty()
        {
            return false;
        }
        let text = text.to_string();
        clipboard::set_text(&text)
    }

    fn cut_selection(&mut self) -> bool
    {
        if !self.copy_selection()
        {
            return false;
        }
        self.delete_selection()
    }

    fn paste(&mut self) -> bool
    {
        let Some(text) = clipboard::get_text()
        else
        {
            return false;
        };
        if text.is_empty()
        {
            return false;
        }
        self.insert(&text)
    }

    fn display(&self) -> String
    {
        let value = if self.password
        {
            "\u{2022}".repeat(self.text.chars().count())
        }
        else
        {
            self.text.clone()
        };
        if self.preedit.is_empty()
        {
            return value;
        }
        let byte = byte_of(&value, self.cursor);
        let mut composed = String::with_capacity(value.len() + self.preedit.len());
        composed.push_str(&value[..byte]);
        composed.push_str(&self.preedit);
        composed.push_str(&value[byte..]);
        composed
    }

    fn cursor_chars(&self) -> usize
    {
        self.cursor + self.preedit.chars().count()
    }

    fn cursor_visible(&self) -> bool
    {
        (self.cursor_blink % 1.0) < 0.5
    }

    fn cursor_position(&self, layout: &TextLayout) -> CursorPosition
    {
        let display = self.display();
        let byte = byte_of(&display, self.cursor_chars());
        let at_newline_start =
            byte == 0 || display.as_bytes().get(byte - 1) == Some(&b'\n');
        let exact = layout
            .cursors
            .iter()
            .find(|cursor| cursor.index == byte)
            .copied();
        if let Some(exact) = exact
        {
            if !at_newline_start
            {
                return exact;
            }
        }

        let line_index = display[..byte].bytes().filter(|value| *value == b'\n').count();
        let line = layout.lines.get(line_index).copied().unwrap_or_else(|| {
            let last = layout
                .lines
                .last()
                .copied()
                .unwrap_or(LineMetric {
                    top: 0.0,
                    height: self.font_size * 1.3,
                });
            LineMetric {
                top: last.top + last.height,
                height: last.height,
            }
        });

        if at_newline_start
        {
            return CursorPosition {
                index: byte,
                x: 0.0,
                y: line.top,
                height: line.height,
            };
        }

        let on_line = |cursor: &&CursorPosition| (cursor.y - line.top).abs() < 0.5;
        if let Some(cursor) = layout.cursors.iter().filter(on_line).find(|cursor| cursor.index == byte)
        {
            return *cursor;
        }
        if let Some(cursor) = layout
            .cursors
            .iter()
            .filter(on_line)
            .min_by_key(|cursor| cursor.index.abs_diff(byte))
        {
            return *cursor;
        }
        if let Some(exact) = exact
        {
            return exact;
        }
        layout.cursors.last().copied().unwrap_or(CursorPosition {
            index: byte,
            x: 0.0,
            y: line.top,
            height: line.height,
        })
    }

    fn adjust_scroll(&mut self)
    {
        let inner = self.bounds.inset(self.padding).size();
        if inner.is_empty()
        {
            return;
        }
        let cursor = match self.cached.as_ref()
        {
            Some(layout) => self.cursor_position(layout),
            None => return,
        };
        let mut scroll = self.scroll;
        if cursor.x < scroll.x
        {
            scroll.x = cursor.x;
        }
        if cursor.x > scroll.x + inner.width
        {
            scroll.x = cursor.x - inner.width;
        }
        if self.multiline
        {
            if cursor.y < scroll.y
            {
                scroll.y = cursor.y;
            }
            if cursor.y + cursor.height > scroll.y + inner.height
            {
                scroll.y = cursor.y + cursor.height - inner.height;
            }
        }
        else
        {
            scroll.y = 0.0;
        }
        scroll.x = scroll.x.max(0.0);
        scroll.y = scroll.y.max(0.0);
        self.scroll = scroll;
    }

    fn cursor_from_point(&self, point: Point) -> usize
    {
        let Some(layout) = &self.cached
        else
        {
            return self.cursor;
        };
        let inner = self.bounds.inset(self.padding);
        let x = point.x - inner.min.x + self.scroll.x;
        let y = point.y - inner.min.y + self.scroll.y;
        let mut best = 0usize;
        let mut best_distance = f32::MAX;
        let mut on_line = false;
        for cursor in &layout.cursors
        {
            if y >= cursor.y && y < cursor.y + cursor.height
            {
                on_line = true;
                let distance = (x - cursor.x).abs();
                if distance < best_distance
                {
                    best_distance = distance;
                    best = cursor.index;
                }
            }
        }
        if !on_line
        {
            for cursor in &layout.cursors
            {
                let vertical =
                    (y - cursor.y).abs().min((y - (cursor.y + cursor.height)).abs());
                let distance = (x - cursor.x).abs() + vertical * 2.0;
                if distance < best_distance
                {
                    best_distance = distance;
                    best = cursor.index;
                }
            }
        }
        let display = self.display();
        let display_chars = display
            .char_indices()
            .take_while(|(index, _)| *index < best)
            .count()
            .min(display.chars().count());
        let preedit_chars = self.preedit.chars().count();
        if display_chars <= self.cursor
        {
            display_chars
        }
        else
        {
            (display_chars - preedit_chars).max(self.cursor)
        }
        .min(self.text.chars().count())
    }

    fn notify_change(&mut self)
    {
        if let Some(callback) = &mut self.on_change
        {
            callback(&self.text);
        }
    }

    fn insert(&mut self, value: &str) -> bool
    {
        self.cursor_blink = 0.0;
        let filtered: String = value
            .chars()
            .filter(|character| !character.is_control() || (self.multiline && *character == '\n'))
            .collect();
        if filtered.is_empty()
        {
            return false;
        }
        if let Some((start, end)) = self.selection()
        {
            let start_byte = byte_of(&self.text, start);
            let end_byte = byte_of(&self.text, end);
            self.text.replace_range(start_byte..end_byte, "");
            self.cursor = start;
            self.selection_anchor = None;
        }
        let byte = byte_of(&self.text, self.cursor);
        self.text.insert_str(byte, &filtered);
        self.cursor += filtered.chars().count();
        self.cached_key = None;
        self.notify_change();
        true
    }

    fn delete_before(&mut self) -> bool
    {
        if self.delete_selection()
        {
            return true;
        }
        if self.cursor == 0
        {
            return false;
        }
        let end = byte_of(&self.text, self.cursor);
        let start = byte_of(&self.text, self.cursor - 1);
        self.text.replace_range(start..end, "");
        self.cursor -= 1;
        self.cached_key = None;
        self.notify_change();
        true
    }

    fn delete_after(&mut self) -> bool
    {
        if self.delete_selection()
        {
            return true;
        }
        if self.cursor >= self.text.chars().count()
        {
            return false;
        }
        let start = byte_of(&self.text, self.cursor);
        let end = byte_of(&self.text, self.cursor + 1);
        self.text.replace_range(start..end, "");
        self.cached_key = None;
        self.notify_change();
        true
    }

    fn on_key(&mut self, key: Key, modifiers: Modifiers) -> EventResponse
    {
        self.cursor_blink = 0.0;
        let control = modifiers.ctrl || modifiers.logo;
        match key
        {
            Key::Backspace => {
                if self.delete_before()
                {
                    EventResponse::LAYOUT
                }
                else
                {
                    EventResponse::NONE
                }
            }
            Key::Delete => {
                if self.delete_after()
                {
                    EventResponse::LAYOUT
                }
                else
                {
                    EventResponse::NONE
                }
            }
            Key::ArrowLeft => {
                self.move_cursor(self.cursor.saturating_sub(1), modifiers.shift);
                EventResponse::PAINT
            }
            Key::ArrowRight => {
                self.move_cursor(
                    (self.cursor + 1).min(self.text.chars().count()),
                    modifiers.shift,
                );
                EventResponse::PAINT
            }
            Key::Home => {
                self.move_cursor(0, modifiers.shift);
                EventResponse::PAINT
            }
            Key::End => {
                self.move_cursor(self.text.chars().count(), modifiers.shift);
                EventResponse::PAINT
            }
            Key::Character(character) if control => {
                match character.to_ascii_lowercase()
                {
                    'a' => {
                        self.select_all();
                        EventResponse::PAINT
                    }
                    'c' => {
                        self.copy_selection();
                        EventResponse::NONE
                    }
                    'x' => {
                        if self.cut_selection()
                        {
                            EventResponse::LAYOUT
                        }
                        else
                        {
                            EventResponse::NONE
                        }
                    }
                    'v' => {
                        if self.paste()
                        {
                            EventResponse::LAYOUT
                        }
                        else
                        {
                            EventResponse::NONE
                        }
                    }
                    _ => EventResponse::NONE,
                }
            }
            Key::Enter => {
                if self.multiline
                {
                    if self.insert("\n")
                    {
                        EventResponse::LAYOUT
                    }
                    else
                    {
                        EventResponse::NONE
                    }
                }
                else
                {
                    self.preedit.clear();
                    if let Some(callback) = &mut self.on_submit
                    {
                        callback(&self.text);
                    }
                    EventResponse::PAINT
                }
            }
            _ => EventResponse::NONE,
        }
    }

    fn on_ime(&mut self, ime: &ImeEvent) -> EventResponse
    {
        self.cursor_blink = 0.0;
        match ime
        {
            ImeEvent::Preedit(text, _) => {
                self.preedit = text.clone();
                EventResponse::LAYOUT
            }
            ImeEvent::Commit(text) => {
                self.preedit.clear();
                if self.insert(text)
                {
                    EventResponse::LAYOUT
                }
                else
                {
                    EventResponse::PAINT
                }
            }
            ImeEvent::Disabled => {
                if self.preedit.is_empty()
                {
                    EventResponse::NONE
                }
                else
                {
                    self.preedit.clear();
                    EventResponse::LAYOUT
                }
            }
            ImeEvent::Enabled => EventResponse::PAINT,
        }
    }
}

impl Widget for TextBox
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let inner_width = (self.width - self.padding.horizontal()).max(1.0);
        let wrap_width = if self.multiline
        {
            Some(inner_width)
        }
        else
        {
            None
        };
        let display = self.display();
        let key = TextBoxKey {
            display_hash: hash_text(&display),
            placeholder_hash: hash_text(&self.placeholder),
            font_bits: self.font_size.to_bits(),
            width_bits: inner_width.to_bits(),
            scale_bits: self.scale.to_bits(),
        };
        if self.cached_key.as_ref() != Some(&key)
        {
            let mut system = global().lock().expect("text system poisoned");
            self.cached = Some(system.layout(
                &display,
                self.font_size,
                wrap_width,
                self.scale.max(0.1),
            ));
            self.placeholder_layout = if display.is_empty() && !self.placeholder.is_empty()
            {
                Some(system.layout(
                    &self.placeholder,
                    self.font_size,
                    wrap_width,
                    self.scale.max(0.1),
                ))
            }
            else
            {
                None
            };
            self.cached_key = Some(key);
        }
        self.adjust_scroll();
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let state = InteractionState::resolve(false, self.pressed, self.hovered);
        self.skin.paint(rect, state, self.focused, ctx);

        let inner = rect.inset(self.padding);
        if inner.is_empty()
        {
            return;
        }
        let offset = Point::new(inner.min.x - self.scroll.x, inner.min.y - self.scroll.y);
        ctx.push_clip(inner);
        if let Some(layout) = &self.cached
        {
            let display = self.display();
            if let Some((start, end)) = self.selection()
            {
                let start_byte = byte_of(&display, start);
                let end_byte = byte_of(&display, end);
                let mut rows: Vec<(f32, f32, f32, f32)> = Vec::new();
                for cursor in &layout.cursors
                {
                    if cursor.index < start_byte || cursor.index > end_byte
                    {
                        continue;
                    }
                    if let Some(row) = rows
                        .iter_mut()
                        .find(|(y, _, _, _)| (*y - cursor.y).abs() < 0.5)
                    {
                        row.1 = row.1.min(cursor.x);
                        row.2 = row.2.max(cursor.x);
                    }
                    else
                    {
                        rows.push((cursor.y, cursor.x, cursor.x, cursor.height));
                    }
                }
                for (y, min_x, max_x, height) in rows
                {
                    if max_x > min_x
                    {
                        ctx.rect(
                            Rect::from_xywh(
                                offset.x + min_x,
                                offset.y + y,
                                max_x - min_x,
                                height,
                            ),
                            BoxStyle::fill(self.skin.selection_color()),
                        );
                    }
                }
            }
            if display.is_empty()
            {
                if let Some(placeholder) = &self.placeholder_layout
                {
                    let color = self.skin.placeholder_color();
                    for quad in &placeholder.quads
                    {
                        ctx.image(
                            quad.rect.translate(offset),
                            quad.uv,
                            TextureId::GLYPH_ATLAS,
                            color,
                            0.0,
                        );
                    }
                }
            }
            else
            {
                let color = self.skin.text_color();
                for quad in &layout.quads
                {
                    ctx.image(
                        quad.rect.translate(offset),
                        quad.uv,
                        TextureId::GLYPH_ATLAS,
                        color,
                        0.0,
                    );
                }
            }
            if self.focused && self.cursor_visible()
            {
                let cursor = self.cursor_position(layout);
                let x = offset.x + cursor.x;
                let y = offset.y + cursor.y;
                ctx.line(
                    Point::new(x, y),
                    Point::new(x, y + cursor.height),
                    1.5,
                    self.skin.cursor_color(),
                );
            }
        }
        ctx.pop_clip();
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::Focus(focused) => {
                self.focused = *focused;
                self.cursor_blink = 0.0;
                self.preedit.clear();
                EventResponse::PAINT
            }
            UiEvent::MouseMove { .. } => {
                let mut response = EventResponse::NONE;
                if !self.hovered
                {
                    self.hovered = true;
                    response = EventResponse::PAINT;
                }
                if self.pressed
                {
                    self.cursor = self.cursor_from_point(ctx.pointer);
                    self.adjust_scroll();
                    response = EventResponse::PAINT;
                }
                response
            }
            UiEvent::MouseLeave => {
                self.hovered = false;
                self.pressed = false;
                EventResponse::PAINT
            }
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                self.pressed = true;
                self.focused = true;
                self.cursor_blink = 0.0;
                self.cursor = self.cursor_from_point(ctx.pointer);
                self.selection_anchor = Some(self.cursor);
                self.adjust_scroll();
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp { .. } => {
                self.pressed = false;
                if self.selection_anchor == Some(self.cursor)
                {
                    self.selection_anchor = None;
                }
                EventResponse::CONSUMED.paint()
            }
            UiEvent::KeyDown { key, modifiers, .. } => self.on_key(*key, *modifiers),
            UiEvent::Text(text) => {
                if ctx.modifiers.ctrl || ctx.modifiers.alt || ctx.modifiers.logo
                {
                    return EventResponse::NONE;
                }
                if self.insert(text)
                {
                    EventResponse::LAYOUT
                }
                else
                {
                    EventResponse::NONE
                }
            }
            UiEvent::Ime(ime) => self.on_ime(ime),
            _ => EventResponse::NONE,
        }
    }

    fn tick(&mut self, dt: f32) -> bool
    {
        if !self.focused
        {
            self.cursor_blink = 0.0;
            return false;
        }
        self.cursor_blink = (self.cursor_blink + dt.max(0.0)) % 1.0;
        true
    }

    fn focusable(&self) -> bool
    {
        true
    }
}

fn byte_of(text: &str, char_index: usize) -> usize
{
    text.char_indices()
        .nth(char_index)
        .map(|(index, _)| index)
        .unwrap_or(text.len())
}


fn hash_text(text: &str) -> u64
{
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes()
    {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
#[cfg(test)]
mod textbox_tests
{
    use super::*;

    #[test]
    fn caret_moves_to_next_line_after_newline()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic())
            .multiline(true)
            .width(200.0)
            .height(80.0);
        input.set_text("a\n");
        input.measure(
            vexa_core::Constraints::tight(vexa_core::Size::new(200.0, 80.0)),
            &[],
        );
        let layout = input.cached.as_ref().expect("layout");
        let caret = input.cursor_position(layout);
        assert!(caret.y > 0.0);
        assert_eq!(caret.x, 0.0);
    }

    #[test]
    fn selection_replaces_text_on_insert()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic());
        input.set_text("hello world");
        input.select(6, 11);
        assert_eq!(input.selection(), Some((6, 11)));
        assert!(input.insert("there"));
        assert_eq!(input.text_value(), "hello there");
        assert_eq!(input.selection(), None);
        assert_eq!(input.cursor, 11);
    }

    #[test]
    fn backspace_deletes_selection()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic());
        input.set_text("hello");
        input.select(1, 4);
        assert!(input.delete_before());
        assert_eq!(input.text_value(), "ho");
        assert_eq!(input.cursor, 1);
    }

    #[test]
    fn shift_arrows_extend_and_clear_selection()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic());
        input.set_text("abc");
        input.cursor = 2;
        input.on_key(
            Key::ArrowLeft,
            Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        );
        assert_eq!(input.selection(), Some((1, 2)));
        input.on_key(
            Key::ArrowLeft,
            Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        );
        assert_eq!(input.selection(), Some((0, 2)));
        input.on_key(Key::ArrowRight, Modifiers::default());
        assert_eq!(input.selection(), None);
        assert_eq!(input.cursor, 1);
    }

    #[test]
    fn ctrl_a_selects_all_text()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic());
        input.set_text("abc");
        input.on_key(
            Key::Character('a'),
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        );
        assert_eq!(input.selection(), Some((0, 3)));
    }

    #[test]
    fn ctrl_text_is_ignored()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic());
        input.set_text("abc");
        let mut ids = vexa_core::UiTree::new();
        let id = ids.add(vexa_core::Solid::new(vexa_core::Color::WHITE).size(1.0, 1.0));
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let mut ctx = EventCtx {
            id,
            focus: &mut focus,
            capture: &mut capture,
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
            focused: false,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            pointer: Point::ZERO,
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        input.event(&UiEvent::Text("v".to_string()), &mut ctx);
        assert_eq!(input.text_value(), "abc");
    }

    #[test]
    fn cursor_blinks_while_focused()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic());
        assert!(!input.tick(0.25));
        input.focused = true;
        assert!(input.tick(0.25));
        assert!(input.cursor_visible());
        assert!(input.tick(0.3));
        assert!(!input.cursor_visible());
        assert!(input.tick(0.5));
        assert!(input.cursor_visible());
    }

    #[test]
    fn drag_selects_across_multiple_lines()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic())
            .multiline(true)
            .width(320.0)
            .height(160.0);
        input.set_text(
            "hello world / 你好世界\nhello world / 你好世界\nhello world / 你好世界\nhello world / 你好世界",
        );
        input.measure(
            vexa_core::Constraints::tight(vexa_core::Size::new(320.0, 160.0)),
            &[],
        );
        input.arrange(Rect::from_xywh(0.0, 0.0, 320.0, 160.0), &[]);


        let mut ids = vexa_core::UiTree::new();
        let id = ids.add(vexa_core::Solid::new(vexa_core::Color::WHITE).size(1.0, 1.0));
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let mut ctx = EventCtx {
            id,
            focus: &mut focus,
            capture: &mut capture,
            modifiers: Modifiers::default(),
            focused: true,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            pointer: Point::new(12.0, 10.0),
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        input.event(
            &UiEvent::MouseDown {
                pos: Point::new(12.0, 10.0),
                button: MouseButton::Left,
            },
            &mut ctx,
        );
        ctx.pointer = Point::new(12.0, 70.0);
        input.event(
            &UiEvent::MouseMove {
                pos: Point::new(12.0, 70.0),
            },
            &mut ctx,
        );

        let (start, end) = input.selection().expect("selection");
        assert!(end > start, "selection should not be empty");
        assert!(end > 20, "selection should span multiple lines, got {start}..{end}");
        let selected = input.selected_text().expect("selected text");
        assert!(selected.contains('\n'), "selected text should contain line breaks");
    }

    #[test]
    fn ime_preedit_stays_at_cursor_line()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic())
            .multiline(true)
            .width(320.0)
            .height(120.0);
        input.set_text("first line\nsecond line\nthird line");
        input.cursor = "first line\nsecond ".chars().count();
        input.preedit = "中文".to_string();

        let display = input.display();
        assert!(
            display.contains("second 中文line"),
            "preedit should stay at the cursor, got {display:?}"
        );
        assert!(
            !display.ends_with("中文"),
            "preedit must not be appended at the end"
        );
        assert_eq!(input.cursor_chars(), input.cursor + 2);
    }

    #[test]
    fn ime_commit_inserts_at_cursor()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic())
            .multiline(true)
            .width(320.0)
            .height(120.0);
        input.set_text("first\nsecond\nthird");
        input.cursor = "first\nsecond".chars().count();
        input.preedit = "中文".to_string();

        input.preedit.clear();
        input.insert("中文");

        assert_eq!(input.text_value(), "first\nsecond中文\nthird");
        assert_eq!(input.cursor, "first\nsecond中文".chars().count());
    }

    #[test]
    fn click_second_line_stays_on_second_line()
    {
        let mut input = TextBox::new(vexa_core::PrimitiveTextBoxSkin::basic())
            .multiline(true)
            .width(320.0)
            .height(160.0);
        input.set_text("abc\ndef\nghi");
        input.measure(
            vexa_core::Constraints::tight(vexa_core::Size::new(320.0, 160.0)),
            &[],
        );
        input.arrange(Rect::from_xywh(0.0, 0.0, 320.0, 160.0), &[]);

        let cursor = input.cursor_from_point(Point::new(20.0, 35.0));
        assert!(
            (4..8).contains(&cursor),
            "click on line 2 should land on line 2, got {cursor}"
        );

        let cursor = input.cursor_from_point(Point::new(20.0, 10.0));
        assert!(
            cursor < 4,
            "click on line 1 should land on line 1, got {cursor}"
        );
    }
}