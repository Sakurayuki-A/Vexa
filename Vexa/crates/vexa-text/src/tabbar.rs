use vexa_core::{
    BoxStyle, Color, Constraints, EventCtx, EventResponse, Key, MouseButton, PaintCtx, Point, Rect,
    Size, UiEvent, Widget,
};

use crate::{global, hash_text, TextLayout};

pub trait TabBarSkin: 'static
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>);

    fn paint_tab(&self, rect: Rect, selected: bool, hovered: bool, ctx: &mut PaintCtx<'_>);

    fn text_color(&self, selected: bool) -> Color;

    fn indicator_color(&self) -> Color;

    fn indicator_height(&self) -> f32;
}

pub struct PrimitiveTabBarSkin
{
    pub fill: Color,
    pub border: Color,
    pub hovered: Color,
    pub selected: Color,
    pub text: Color,
    pub text_muted: Color,
    pub indicator: Color,
}

impl PrimitiveTabBarSkin
{
    pub fn basic() -> Self
    {
        Self {
            fill: Color::WHITE,
            border: Color::hex_rgb(0xE0E0E0),
            hovered: Color::hex_rgb(0xF7F7F7),
            selected: Color::hex_rgb(0xF2F2F2),
            text: Color::BLACK,
            text_muted: Color::hex_rgb(0x666666),
            indicator: Color::BLACK,
        }
    }
}

impl TabBarSkin for PrimitiveTabBarSkin
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(rect, BoxStyle::fill(self.fill));
        ctx.rect(
            Rect::from_xywh(rect.min.x, rect.max.y - 1.0, rect.width(), 1.0),
            BoxStyle::fill(self.border),
        );
    }

    fn paint_tab(&self, rect: Rect, selected: bool, hovered: bool, ctx: &mut PaintCtx<'_>)
    {
        let color = if selected
        {
            Some(self.selected)
        }
        else if hovered
        {
            Some(self.hovered)
        }
        else
        {
            None
        };
        if let Some(color) = color
        {
            ctx.rect(rect, BoxStyle::fill(color));
        }
    }

    fn text_color(&self, selected: bool) -> Color
    {
        if selected
        {
            self.text
        }
        else
        {
            self.text_muted
        }
    }

    fn indicator_color(&self) -> Color
    {
        self.indicator
    }

    fn indicator_height(&self) -> f32
    {
        2.0
    }
}

pub struct TabBar
{
    pub skin: Box<dyn TabBarSkin>,
    pub items: Vec<String>,
    pub selected: usize,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub scale: f32,
    hovered: Option<usize>,
    focused: bool,
    bounds: Rect,
    layouts: Vec<TextLayout>,
    cached_key: Option<(u64, u32, u32)>,
    on_change: Option<Box<dyn FnMut(usize)>>,
}

impl TabBar
{
    pub fn new(skin: impl TabBarSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            items: Vec::new(),
            selected: 0,
            width: 360.0,
            height: 40.0,
            font_size: 14.0,
            scale: 1.0,
            hovered: None,
            focused: false,
            bounds: Rect::ZERO,
            layouts: Vec::new(),
            cached_key: None,
            on_change: None,
        }
    }

    pub fn items<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.items = items.into_iter().map(Into::into).collect();
        self.selected = 0;
        self.cached_key = None;
        self
    }

    pub fn selected(mut self, selected: usize) -> Self
    {
        self.selected = selected.min(self.items.len().saturating_sub(1));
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

    fn tab_width(&self) -> f32
    {
        if self.items.is_empty()
        {
            0.0
        }
        else
        {
            self.bounds.width() / self.items.len() as f32
        }
    }

    fn tab_at(&self, point: Point) -> Option<usize>
    {
        if !self.bounds.contains(point) || self.items.is_empty()
        {
            return None;
        }
        let width = self.tab_width();
        if width <= 0.0
        {
            return None;
        }
        let index = ((point.x - self.bounds.min.x) / width) as usize;
        if index < self.items.len()
        {
            Some(index)
        }
        else
        {
            None
        }
    }

    fn select(&mut self, index: usize) -> bool
    {
        if index >= self.items.len() || index == self.selected
        {
            return false;
        }
        self.selected = index;
        if let Some(callback) = &mut self.on_change
        {
            callback(index);
        }
        true
    }
}

impl Widget for TabBar
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let mut hash = 0u64;
        for item in &self.items
        {
            hash = hash.rotate_left(1) ^ hash_text(item);
        }
        let key = (hash, self.font_size.to_bits(), self.scale.to_bits());
        if self.cached_key != Some(key)
        {
            let mut system = global().lock().expect("text system poisoned");
            self.layouts = self
                .items
                .iter()
                .map(|item| system.layout(item, self.font_size, None, self.scale.max(0.1)))
                .collect();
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
        self.skin.paint(rect, ctx);
        if self.items.is_empty()
        {
            return;
        }
        let width = self.tab_width();
        let indicator_height = self.skin.indicator_height();
        for (index, layout) in self.layouts.iter().enumerate()
        {
            let tab_rect = Rect::from_xywh(
                rect.min.x + index as f32 * width,
                rect.min.y,
                width,
                rect.height(),
            );
            let selected = index == self.selected;
            self.skin
                .paint_tab(tab_rect, selected, self.hovered == Some(index), ctx);
            let offset = Point::new(
                tab_rect.center().x - layout.size.width * 0.5,
                tab_rect.center().y - layout.size.height * 0.5,
            );
            let color = self.skin.text_color(selected);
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
            if selected && indicator_height > 0.0
            {
                ctx.rect(
                    Rect::from_xywh(
                        tab_rect.min.x,
                        tab_rect.max.y - indicator_height,
                        tab_rect.width(),
                        indicator_height,
                    ),
                    BoxStyle::fill(self.skin.indicator_color()),
                );
            }
        }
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
                let hovered = self.tab_at(ctx.pointer);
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
            UiEvent::MouseLeave => {
                if self.hovered.is_some()
                {
                    self.hovered = None;
                    EventResponse::PAINT
                }
                else
                {
                    EventResponse::NONE
                }
            }
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                if let Some(index) = self.tab_at(ctx.pointer)
                {
                    self.select(index);
                    EventResponse::CONSUMED.paint()
                }
                else
                {
                    EventResponse::NONE
                }
            }
            UiEvent::KeyDown { key, .. } => {
                if !self.focused || self.items.is_empty()
                {
                    return EventResponse::NONE;
                }
                match key
                {
                    Key::ArrowLeft => {
                        let next = self
                            .selected
                            .checked_sub(1)
                            .unwrap_or(self.items.len() - 1);
                        if self.select(next)
                        {
                            EventResponse::PAINT
                        }
                        else
                        {
                            EventResponse::NONE
                        }
                    }
                    Key::ArrowRight => {
                        let next = (self.selected + 1) % self.items.len();
                        if self.select(next)
                        {
                            EventResponse::PAINT
                        }
                        else
                        {
                            EventResponse::NONE
                        }
                    }
                    _ => EventResponse::NONE,
                }
            }
            _ => EventResponse::NONE,
        }
    }

    fn focusable(&self) -> bool
    {
        true
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn select_updates_index_and_callback()
    {
        let selected = Rc::new(Cell::new(0usize));
        let counter = selected.clone();
        let mut bar = TabBar::new(PrimitiveTabBarSkin::basic())
            .items(["A", "B", "C"])
            .width(300.0)
            .on_change(move |index| counter.set(index));
        bar.arrange(Rect::from_xywh(0.0, 0.0, 300.0, 40.0), &[]);
        assert!(bar.select(1));
        assert_eq!(bar.selected, 1);
        assert_eq!(selected.get(), 1);
        assert!(!bar.select(1));
    }
}