use std::cell::RefCell;
use std::rc::Rc;

use vexa_core::{
    ChevronDirection, Color, Constraints, EventCtx, EventResponse, InteractionState, Key,
    MouseButton, PaintCtx, Point, Rect, Size, UiEvent, Widget,
};

use crate::{global, hash_text, ListView, PrimitiveListViewSkin, TextLayout};

pub trait ComboBoxSkin: 'static
{
    fn paint(&self, rect: Rect, state: InteractionState, focused: bool, ctx: &mut PaintCtx<'_>);

    fn text_color(&self) -> Color;

    fn placeholder_color(&self) -> Color;

    fn paint_arrow(&self, rect: Rect, ctx: &mut PaintCtx<'_>);
}

pub struct PrimitiveComboBoxSkin
{
    pub radius: f32,
    pub border_width: f32,
    pub idle_fill: Color,
    pub idle_border: Color,
    pub hover_border: Color,
    pub focus_border: Color,
    pub text: Color,
    pub placeholder: Color,
    pub arrow: Color,
}

impl PrimitiveComboBoxSkin
{
    pub fn basic() -> Self
    {
        Self {
            radius: 0.0,
            border_width: 1.0,
            idle_fill: Color::WHITE,
            idle_border: Color::hex_rgb(0x999999),
            hover_border: Color::BLACK,
            focus_border: Color::BLACK,
            text: Color::BLACK,
            placeholder: Color::hex_rgb(0x999999),
            arrow: Color::BLACK,
        }
    }
}

impl ComboBoxSkin for PrimitiveComboBoxSkin
{
    fn paint(&self, rect: Rect, state: InteractionState, focused: bool, ctx: &mut PaintCtx<'_>)
    {
        let hovered = matches!(state, InteractionState::Hovered | InteractionState::Pressed);
        let border = if focused
        {
            self.focus_border
        }
        else if hovered
        {
            self.hover_border
        }
        else
        {
            self.idle_border
        };
        ctx.rect(
            rect,
            vexa_core::BoxStyle::rounded(self.idle_fill, self.radius)
                .border(self.border_width, border),
        );
    }

    fn text_color(&self) -> Color
    {
        self.text
    }

    fn placeholder_color(&self) -> Color
    {
        self.placeholder
    }

    fn paint_arrow(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let center = Point::new((rect.max.x - 16.0).round(), rect.center().y.round());
        ctx.chevron(center, ChevronDirection::Down, 4.0, 2.0, 1.0, self.arrow);
    }
}

pub struct ComboBox
{
    pub skin: Box<dyn ComboBoxSkin>,
    pub items: Vec<String>,
    pub selected: Option<usize>,
    pub placeholder: String,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub scale: f32,
    focused: bool,
    hovered: bool,
    pressed: bool,
    bounds: Rect,
    cached: Option<TextLayout>,
    cached_key: Option<(u64, u32, u32, u32)>,
    shared: Rc<RefCell<Option<usize>>>,
    on_change: Option<Box<dyn FnMut(usize)>>,
}

impl ComboBox
{
    pub fn new(skin: impl ComboBoxSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            items: Vec::new(),
            selected: None,
            placeholder: String::new(),
            width: 220.0,
            height: 36.0,
            font_size: 14.0,
            scale: 1.0,
            focused: false,
            hovered: false,
            pressed: false,
            bounds: Rect::ZERO,
            cached: None,
            cached_key: None,
            shared: Rc::new(RefCell::new(None)),
            on_change: None,
        }
    }

    pub fn items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self
    {
        self.selected = selected.filter(|index| *index < self.items.len());
        *self.shared.borrow_mut() = self.selected;
        self.cached_key = None;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self
    {
        self.placeholder = placeholder.into();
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

    pub fn on_change(mut self, callback: impl FnMut(usize) + 'static) -> Self
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    fn display(&self) -> (&str, bool)
    {
        match self.selected.and_then(|index| self.items.get(index))
        {
            Some(item) => (item.as_str(), false),
            None => (self.placeholder.as_str(), true),
        }
    }

    fn state(&self) -> InteractionState
    {
        InteractionState::resolve(false, self.pressed, self.hovered)
    }

    fn cycle(&mut self) -> bool
    {
        if self.items.is_empty()
        {
            return false;
        }
        let next = match self.selected
        {
            Some(index) => (index + 1) % self.items.len(),
            None => 0,
        };
        self.selected = Some(next);
        self.cached_key = None;
        if let Some(callback) = &mut self.on_change
        {
            callback(next);
        }
        true
    }
}

impl Widget for ComboBox
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let (text, placeholder) = self.display();
        let text = text.to_string();
        let key = (
            hash_text(&text),
            self.font_size.to_bits(),
            placeholder as u32,
            self.scale.to_bits(),
        );
        if self.cached_key != Some(key)
        {
            self.cached = Some(
                global()
                    .lock()
                    .expect("text system poisoned")
                    .layout(&text, self.font_size, None, self.scale.max(0.1)),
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
        self.skin.paint(rect, self.state(), self.focused, ctx);
        let text_area = Rect::from_xywh(
            rect.min.x + 14.0,
            rect.min.y,
            (rect.width() - 40.0).max(1.0),
            rect.height(),
        );
        if let Some(layout) = &self.cached
        {
            ctx.push_clip(text_area);
            let offset = Point::new(
                text_area.min.x,
                text_area.min.y + (text_area.height() - layout.size.height) * 0.5,
            );
            let (_, placeholder) = self.display();
            let color = if placeholder
            {
                self.skin.placeholder_color()
            }
            else
            {
                self.skin.text_color()
            };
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
            ctx.pop_clip();
        }
        self.skin.paint_arrow(rect, ctx);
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
                if !self.items.is_empty()
                {
                    let item_height = 28.0;
                    let visible = self.items.len().min(6) as f32;
                    let height = visible * item_height;
                    let shared = self.shared.clone();
                    let list = ListView::new(PrimitiveListViewSkin::basic())
                        .items(self.items.clone())
                        .selected(self.selected)
                        .width(self.width)
                        .height(height)
                        .item_height(item_height)
                        .on_change(move |index| {
                            *shared.borrow_mut() = Some(index);
                        });
                    ctx.open_popup(
                        list,
                        Size::new(self.width, height),
                        Point::new(0.0, 2.0),
                    );
                }
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp { .. } => {
                self.pressed = false;
                EventResponse::CONSUMED.paint()
            }
            UiEvent::KeyDown { key, .. } => match key
            {
                Key::ArrowDown | Key::ArrowRight => {
                    if self.cycle()
                    {
                        EventResponse::LAYOUT
                    }
                    else
                    {
                        EventResponse::NONE
                    }
                }
                Key::ArrowUp | Key::ArrowLeft => {
                    if self.items.is_empty()
                    {
                        return EventResponse::NONE;
                    }
                    let next = match self.selected
                    {
                        Some(0) | None => self.items.len() - 1,
                        Some(index) => index - 1,
                    };
                    self.selected = Some(next);
                    self.cached_key = None;
                    if let Some(callback) = &mut self.on_change
                    {
                        callback(next);
                    }
                    EventResponse::LAYOUT
                }
                _ => EventResponse::NONE,
            },
            _ => EventResponse::NONE,
        }
    }

    fn poll(&mut self) -> bool
    {
        let shared = *self.shared.borrow();
        if shared != self.selected
        {
            self.selected = shared;
            self.cached_key = None;
            if let Some(index) = shared
            {
                if let Some(callback) = &mut self.on_change
                {
                    callback(index);
                }
            }
            true
        }
        else
        {
            false
        }
    }

    fn focusable(&self) -> bool
    {
        true
    }
}