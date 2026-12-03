use std::cell::RefCell;
use std::rc::Rc;

use vexa_core::{
    ButtonSkin, ChevronDirection, Color, Constraints, EventCtx, EventResponse, InteractionState,
    MouseButton, PaintCtx, Point, Rect, Size, UiEvent, Widget,
};

use crate::{global, hash_text, TextLayout};

#[derive(Clone, Debug)]
pub struct MenuItem
{
    pub label: String,
    pub shortcut: String,
    pub disabled: bool,
    pub separator_before: bool,
}

impl MenuItem
{
    pub fn new(label: impl Into<String>) -> Self
    {
        Self {
            label: label.into(),
            shortcut: String::new(),
            disabled: false,
            separator_before: false,
        }
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self
    {
        self.shortcut = shortcut.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self
    {
        self.disabled = disabled;
        self
    }

    pub fn separator_before(mut self, separator: bool) -> Self
    {
        self.separator_before = separator;
        self
    }
}

pub trait MenuSkin: 'static
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>);

    fn paint_item(&self, rect: Rect, hovered: bool, disabled: bool, ctx: &mut PaintCtx<'_>);

    fn text_color(&self, disabled: bool) -> Color;

    fn shortcut_color(&self) -> Color;

    fn paint_separator(&self, rect: Rect, ctx: &mut PaintCtx<'_>);
}

pub struct PrimitiveMenuSkin
{
    pub fill: Color,
    pub border: Color,
    pub hovered: Color,
    pub disabled: Color,
    pub text: Color,
    pub shortcut: Color,
    pub separator: Color,
    pub radius: f32,
    pub border_width: f32,
}

impl PrimitiveMenuSkin
{
    pub fn basic() -> Self
    {
        Self {
            fill: Color::WHITE,
            border: Color::hex_rgb(0xCCCCCC),
            hovered: Color::hex_rgb(0xF2F2F2),
            disabled: Color::hex_rgb(0x999999),
            text: Color::BLACK,
            shortcut: Color::hex_rgb(0x888888),
            separator: Color::hex_rgb(0xE6E6E6),
            radius: 0.0,
            border_width: 1.0,
        }
    }
}

impl MenuSkin for PrimitiveMenuSkin
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(
            rect,
            vexa_core::BoxStyle::rounded(self.fill, self.radius)
                .border(self.border_width, self.border),
        );
    }

    fn paint_item(&self, rect: Rect, hovered: bool, _disabled: bool, ctx: &mut PaintCtx<'_>)
    {
        if hovered
        {
            ctx.rect(
                rect.inset(vexa_core::EdgeInsets::only(4.0, 1.0, 4.0, 1.0)),
                vexa_core::BoxStyle::fill(self.hovered),
            );
        }
    }

    fn text_color(&self, disabled: bool) -> Color
    {
        if disabled
        {
            self.disabled
        }
        else
        {
            self.text
        }
    }

    fn shortcut_color(&self) -> Color
    {
        self.shortcut
    }

    fn paint_separator(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(rect, vexa_core::BoxStyle::fill(self.separator));
    }
}

pub struct PopupMenu
{
    pub skin: Box<dyn MenuSkin>,
    pub items: Vec<MenuItem>,
    pub width: f32,
    pub item_height: f32,
    pub font_size: f32,
    pub scale: f32,
    hovered: Option<usize>,
    bounds: Rect,
    layouts: Vec<TextLayout>,
    shortcuts: Vec<TextLayout>,
    cached_key: Option<(u64, u32, u32)>,
    on_select: Option<Box<dyn FnMut(usize)>>,
}

impl PopupMenu
{
    pub fn new(skin: impl MenuSkin, items: Vec<MenuItem>) -> Self
    {
        Self {
            skin: Box::new(skin),
            items,
            width: 200.0,
            item_height: 30.0,
            font_size: 14.0,
            scale: 1.0,
            hovered: None,
            bounds: Rect::ZERO,
            layouts: Vec::new(),
            shortcuts: Vec::new(),
            cached_key: None,
            on_select: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self
    {
        self.width = width;
        self
    }

    pub fn item_height(mut self, height: f32) -> Self
    {
        self.item_height = height;
        self
    }

    pub fn font_size(mut self, size: f32) -> Self
    {
        self.font_size = size;
        self
    }

    pub fn on_select(mut self, callback: impl FnMut(usize) + 'static) -> Self
    {
        self.on_select = Some(Box::new(callback));
        self
    }

    fn item_at(&self, point: Point) -> Option<usize>
    {
        if !self.bounds.contains(point)
        {
            return None;
        }
        let index = ((point.y - self.bounds.min.y) / self.item_height) as usize;
        if index < self.items.len()
        {
            Some(index)
        }
        else
        {
            None
        }
    }
}

impl Widget for PopupMenu
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let mut items_hash = 0u64;
        for item in &self.items
        {
            items_hash = items_hash.rotate_left(1) ^ hash_text(&item.label) ^ hash_text(&item.shortcut);
        }
        let key = (items_hash, self.font_size.to_bits(), self.scale.to_bits());
        if self.cached_key != Some(key)
        {
            let mut system = global().lock().expect("text system poisoned");
            let layouts: Vec<TextLayout> = self
                .items
                .iter()
                .map(|item| system.layout(&item.label, self.font_size, None, self.scale.max(0.1)))
                .collect();
            let shortcuts: Vec<TextLayout> = self
                .items
                .iter()
                .map(|item| {
                    system.layout(
                        &item.shortcut,
                        self.font_size * 0.85,
                        None,
                        self.scale.max(0.1),
                    )
                })
                .collect();
            self.layouts = layouts;
            self.shortcuts = shortcuts;
            self.cached_key = Some(key);
        }
        let height = self.items.len() as f32 * self.item_height;
        constraints.constrain(Size::new(self.width, height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, ctx);
        for (index, item) in self.items.iter().enumerate()
        {
            let y = rect.min.y + index as f32 * self.item_height;
            let item_rect = Rect::from_xywh(rect.min.x, y, rect.width(), self.item_height);
            if item.separator_before
            {
                self.skin.paint_separator(
                    Rect::from_xywh(rect.min.x + 8.0, y, (rect.width() - 16.0).max(0.0), 1.0),
                    ctx,
                );
            }
            self.skin
                .paint_item(item_rect, self.hovered == Some(index), item.disabled, ctx);
            if let Some(layout) = self.layouts.get(index)
            {
                let offset = Point::new(
                    item_rect.min.x + 12.0,
                    y + (self.item_height - layout.size.height) * 0.5,
                );
                let color = self.skin.text_color(item.disabled);
                for quad in &layout.quads
                {
                    ctx.image(
                        quad.rect.translate(offset),
                        quad.uv,
                        vexa_core::TextureId::GLYPH_ATLAS,
                        color,
                        0.0,
                    );
                }
            }
            if let Some(shortcut) = self.shortcuts.get(index)
            {
                if !item.shortcut.is_empty()
                {
                    let offset = Point::new(
                        item_rect.max.x - 12.0 - shortcut.size.width,
                        y + (self.item_height - shortcut.size.height) * 0.5,
                    );
                    let color = self.skin.shortcut_color();
                    for quad in &shortcut.quads
                    {
                        ctx.image(
                            quad.rect.translate(offset),
                            quad.uv,
                            vexa_core::TextureId::GLYPH_ATLAS,
                            color,
                            0.0,
                        );
                    }
                }
            }
        }
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::MouseMove { .. } => {
                let hovered = self.item_at(ctx.pointer);
                if hovered != self.hovered
                {
                    self.hovered = hovered;
                    EventResponse::PAINT
                }
                else
                {
                    EventResponse::NONE
                }
            }
            UiEvent::MouseDown { .. } => {
                if let Some(index) = self.item_at(ctx.pointer)
                {
                    if !self.items[index].disabled
                    {
                        if let Some(callback) = &mut self.on_select
                        {
                            callback(index);
                        }
                        ctx.close_popup = true;
                    }
                    EventResponse::CONSUMED.paint()
                }
                else
                {
                    EventResponse::NONE
                }
            }
            _ => EventResponse::NONE,
        }
    }
}

type MenuCallback = Rc<RefCell<Option<Box<dyn FnMut(usize)>>>>;

pub struct MenuButton
{
    pub button: Box<dyn ButtonSkin>,
    pub label: String,
    pub items: Vec<MenuItem>,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub scale: f32,
    pub text_color: Color,
    pub arrow_color: Color,
    focused: bool,
    hovered: bool,
    pressed: bool,
    bounds: Rect,
    cached: Option<TextLayout>,
    cached_key: Option<(u64, u32, u32)>,
    callback: MenuCallback,
}

impl MenuButton
{
    pub fn new(button: impl ButtonSkin, label: impl Into<String>, items: Vec<MenuItem>) -> Self
    {
        Self {
            button: Box::new(button),
            label: label.into(),
            items,
            width: 160.0,
            height: 36.0,
            font_size: 14.0,
            scale: 1.0,
            text_color: Color::BLACK,
            arrow_color: Color::BLACK,
            focused: false,
            hovered: false,
            pressed: false,
            bounds: Rect::ZERO,
            cached: None,
            cached_key: None,
            callback: Rc::new(RefCell::new(None)),
        }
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

    pub fn text_color(mut self, color: Color) -> Self
    {
        self.text_color = color;
        self
    }

    pub fn arrow_color(mut self, color: Color) -> Self
    {
        self.arrow_color = color;
        self
    }

    pub fn on_select(self, callback: impl FnMut(usize) + 'static) -> Self
    {
        *self.callback.borrow_mut() = Some(Box::new(callback));
        self
    }

    fn state(&self) -> InteractionState
    {
        InteractionState::resolve(false, self.pressed, self.hovered)
    }
}

impl Widget for MenuButton
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let key = (
            hash_text(&self.label),
            self.font_size.to_bits(),
            self.scale.to_bits(),
        );
        if self.cached_key != Some(key)
        {
            self.cached = Some(
                global()
                    .lock()
                    .expect("text system poisoned")
                    .layout(&self.label, self.font_size, None, self.scale.max(0.1)),
            );
            self.cached_key = Some(key);
        }
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.button.paint(rect, self.state(), ctx);
        if let Some(layout) = &self.cached
        {
            let offset = Point::new(
                rect.min.x + 14.0,
                rect.min.y + (rect.height() - layout.size.height) * 0.5,
            );
            for quad in &layout.quads
            {
                ctx.image(
                    quad.rect.translate(offset),
                    quad.uv,
                    vexa_core::TextureId::GLYPH_ATLAS,
                    self.text_color,
                    0.0,
                );
            }
        }
        let center = Point::new((rect.max.x - 16.0).round(), rect.center().y.round());
        ctx.chevron(
            center,
            ChevronDirection::Down,
            4.0,
            2.0,
            1.0,
            self.arrow_color,
        );
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::Focus(focused) => {
                self.focused = *focused;
                EventResponse::PAINT
            }
            UiEvent::MouseMove { .. } => {
                if !self.hovered
                {
                    self.hovered = true;
                    return EventResponse::PAINT;
                }
                EventResponse::NONE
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
                ctx.capture_pointer();
                if ctx.popup_anchor == Some(ctx.id)
                {
                    return EventResponse::CONSUMED.paint();
                }
                let menu_width = self.width.max(200.0);
                let height = self.items.len() as f32 * 30.0;
                let callback = self.callback.clone();
                let menu = PopupMenu::new(PrimitiveMenuSkin::basic(), self.items.clone())
                    .width(menu_width)
                    .item_height(30.0)
                    .font_size(self.font_size)
                    .on_select(move |index| {
                        if let Some(callback) = callback.borrow_mut().as_mut()
                        {
                            callback(index);
                        }
                    });
                ctx.open_popup(
                    menu,
                    Size::new(menu_width, height),
                    Point::new(0.0, 2.0),
                );
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp { .. } => {
                self.pressed = false;
                EventResponse::CONSUMED.paint()
            }
            _ => EventResponse::NONE,
        }
    }

    fn focusable(&self) -> bool
    {
        true
    }
}