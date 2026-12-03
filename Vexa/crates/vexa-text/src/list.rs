use std::collections::HashMap;

use vexa_core::{
    Color, Constraints, EventCtx, EventResponse, PaintCtx, Point, Rect, Size, UiEvent, Widget,
};

use crate::{global, hash_text, TextLayout};

pub trait ListViewSkin: 'static
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>);

    fn paint_border(&self, _rect: Rect, _ctx: &mut PaintCtx<'_>)
    {
    }

    fn paint_item(&self, rect: Rect, selected: bool, hovered: bool, ctx: &mut PaintCtx<'_>);

    fn text_color(&self, selected: bool) -> Color;

    fn paint_scrollbar(&self, rect: Rect, track: Rect, thumb: Rect, ctx: &mut PaintCtx<'_>);

    fn scrollbar_width(&self) -> f32
    {
        6.0
    }

    fn scrollbar_inset(&self) -> f32
    {
        2.0
    }
}

pub struct PrimitiveListViewSkin
{
    pub fill: Color,
    pub border: Color,
    pub border_width: f32,
    pub hovered: Color,
    pub selected: Color,
    pub selected_hovered: Color,
    pub text: Color,
    pub track: Color,
    pub thumb: Color,
}

impl PrimitiveListViewSkin
{
    pub fn basic() -> Self
    {
        Self {
            fill: Color::WHITE,
            border: Color::hex_rgb(0xCCCCCC),
            border_width: 1.0,
            hovered: Color::hex_rgb(0xF0F0F0),
            selected: Color::hex_rgb(0xE4E4E4),
            selected_hovered: Color::hex_rgb(0xD8D8D8),
            text: Color::BLACK,
            track: Color::hex_rgb(0xE8E8E8),
            thumb: Color::hex_rgb(0x999999),
        }
    }
}

impl ListViewSkin for PrimitiveListViewSkin
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(rect, vexa_core::BoxStyle::fill(self.fill));
    }

    fn paint_border(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(
            rect,
            vexa_core::BoxStyle::fill(Color::TRANSPARENT)
                .border(self.border_width, self.border),
        );
    }

    fn paint_item(&self, rect: Rect, selected: bool, hovered: bool, ctx: &mut PaintCtx<'_>)
    {
        let color = if selected
        {
            Some(if hovered
            {
                self.selected_hovered
            }
            else
            {
                self.selected
            })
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
            ctx.rect(rect, vexa_core::BoxStyle::fill(color));
        }
    }

    fn text_color(&self, _selected: bool) -> Color
    {
        self.text
    }

    fn paint_scrollbar(&self, _rect: Rect, track: Rect, thumb: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(track, vexa_core::BoxStyle::fill(self.track));
        ctx.rect(thumb, vexa_core::BoxStyle::fill(self.thumb));
    }
}

pub struct ListView
{
    pub skin: Box<dyn ListViewSkin>,
    pub items: Vec<String>,
    pub selected: Option<usize>,
    pub width: f32,
    pub height: f32,
    pub item_height: f32,
    pub font_size: f32,
    pub scale: f32,
    scroll: f32,
    hovered: Option<usize>,
    bounds: Rect,
    layouts: HashMap<usize, TextLayout>,
    cached_key: Option<(u64, u32, u32)>,
    on_change: Option<Box<dyn FnMut(usize)>>,
}

impl ListView
{
    pub fn new(skin: impl ListViewSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            items: Vec::new(),
            selected: None,
            width: 240.0,
            height: 220.0,
            item_height: 28.0,
            font_size: 14.0,
            scale: 1.0,
            scroll: 0.0,
            hovered: None,
            bounds: Rect::ZERO,
            layouts: HashMap::new(),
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
        self.cached_key = None;
        self
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self
    {
        self.selected = selected.filter(|index| *index < self.items.len());
        self
    }

    pub fn item_height(mut self, height: f32) -> Self
    {
        self.item_height = height;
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

    fn content_height(&self) -> f32
    {
        self.items.len() as f32 * self.item_height
    }

    fn max_scroll(&self) -> f32
    {
        (self.content_height() - self.bounds.height()).max(0.0)
    }

    fn item_at(&self, point: Point) -> Option<usize>
    {
        if !self.bounds.contains(point)
        {
            return None;
        }
        let local_y = point.y - self.bounds.min.y + self.scroll;
        if local_y < 0.0
        {
            return None;
        }
        let index = (local_y / self.item_height) as usize;
        if index < self.items.len()
        {
            Some(index)
        }
        else
        {
            None
        }
    }

    fn scrollbar_track(&self) -> Option<Rect>
    {
        if self.content_height() <= self.bounds.height() + 0.5
        {
            return None;
        }
        let inset = self.skin.scrollbar_inset();
        let width = self.skin.scrollbar_width();
        Some(Rect::from_xywh(
            self.bounds.max.x - inset - width,
            self.bounds.min.y + inset,
            width,
            (self.bounds.height() - inset * 2.0).max(1.0),
        ))
    }

    fn scrollbar_thumb(&self, track: Rect) -> Rect
    {
        let viewport = self.bounds.height();
        let content = self.content_height().max(viewport);
        let ratio = if content > 0.0 { viewport / content } else { 1.0 };
        let length = (track.height() * ratio).max(20.0).min(track.height());
        let offset = if self.max_scroll() > 0.0
        {
            (self.scroll / self.max_scroll()) * (track.height() - length)
        }
        else
        {
            0.0
        };
        Rect::from_xywh(track.min.x, track.min.y + offset, track.width(), length)
    }
}

impl Widget for ListView
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let mut items_hash = 0u64;
        for item in &self.items
        {
            items_hash = items_hash.rotate_left(1) ^ hash_text(item);
        }
        let key = (items_hash, self.font_size.to_bits(), self.scale.to_bits());
        if self.cached_key != Some(key)
        {
            self.layouts.clear();
            self.cached_key = Some(key);
        }
        let viewport = self.height.max(1.0);
        let max_scroll = (self.content_height() - viewport).max(0.0);
        let scroll = self.scroll.clamp(0.0, max_scroll);
        let start = (scroll / self.item_height).floor() as usize;
        let end = (((scroll + viewport) / self.item_height).ceil() as usize + 1)
            .min(self.items.len());
        let mut missing = Vec::new();
        for index in start..end
        {
            if !self.layouts.contains_key(&index)
            {
                missing.push(index);
            }
        }
        if !missing.is_empty()
        {
            let mut system = global().lock().expect("text system poisoned");
            for index in missing
            {
                let layout = system.layout(
                    &self.items[index],
                    self.font_size,
                    None,
                    self.scale.max(0.1),
                );
                self.layouts.insert(index, layout);
            }
        }
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        self.scroll = self.scroll.clamp(0.0, self.max_scroll());
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, ctx);
        if self.items.is_empty()
        {
            return;
        }
        let scroll = self.scroll.clamp(0.0, self.max_scroll());
        let start = (scroll / self.item_height).floor() as usize;
        let end = (((scroll + rect.height()) / self.item_height).ceil() as usize)
            .min(self.items.len());
        ctx.push_clip(rect);
        for index in start..end
        {
            let y = rect.min.y - scroll + index as f32 * self.item_height;
            let item_rect = Rect::from_xywh(rect.min.x, y, rect.width(), self.item_height);
            let selected = self.selected == Some(index);
            let hovered = self.hovered == Some(index);
            self.skin.paint_item(item_rect, selected, hovered, ctx);
            if let Some(layout) = self.layouts.get(&index)
            {
                let offset = Point::new(
                    rect.min.x + 10.0,
                    y + (self.item_height - layout.size.height) * 0.5,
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
            }
        }
        self.skin.paint_border(rect, ctx);
        ctx.pop_clip();
    }

    fn paint_overlay(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        if let Some(track) = self.scrollbar_track()
        {
            let thumb = self.scrollbar_thumb(track);
            self.skin.paint_scrollbar(rect, track, thumb, ctx);
        }
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::Wheel { delta } => {
                let next = (self.scroll - delta.y).clamp(0.0, self.max_scroll());
                if (next - self.scroll).abs() > 0.0001
                {
                    self.scroll = next;
                    EventResponse::CONSUMED.layout()
                }
                else if self.max_scroll() > 0.0
                {
                    EventResponse::CONSUMED
                }
                else
                {
                    EventResponse::NONE
                }
            }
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
            UiEvent::MouseDown { .. } => {
                if let Some(index) = self.item_at(ctx.pointer)
                {
                    self.selected = Some(index);
                    if let Some(callback) = &mut self.on_change
                    {
                        callback(index);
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

#[cfg(test)]
mod tests
{
    use super::*;
    use vexa_core::{EventCtx, MouseButton};

    #[test]
    fn hover_paints_unselected_row()
    {
        let mut id_tree = vexa_core::UiTree::new();
        let id = id_tree.add(vexa_core::Solid::new(Color::WHITE).size(1.0, 1.0));
        let mut list = ListView::new(PrimitiveListViewSkin::basic())
            .items(["Alpha", "Beta"])
            .item_height(20.0)
            .height(40.0);
        list.arrange(Rect::from_xywh(0.0, 0.0, 200.0, 40.0), &[]);
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let point = Point::new(10.0, 25.0);
        let mut ctx = EventCtx {
            id,
            focus: &mut focus,
            capture: &mut capture,
            modifiers: vexa_core::Modifiers::default(),
            pointer: point,
            focused: false,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        list.event(&UiEvent::MouseMove { pos: point }, &mut ctx);
        assert_eq!(list.hovered, Some(1));

        let mut draw = vexa_core::DrawList::new();
        let mut paint = vexa_core::PaintCtx::new(&mut draw);
        list.paint(list.bounds, &mut paint);
        let expected = PrimitiveListViewSkin::basic().hovered;
        assert!(draw.commands().iter().any(|command| {
            matches!(
                command,
                vexa_core::DrawCommand::Rect { style, .. } if style.fill == expected
            )
        }));
    }

    #[test]
    fn click_selects_item()
    {
        let mut id_tree = vexa_core::UiTree::new();
        let id = id_tree.add(vexa_core::Solid::new(Color::WHITE).size(1.0, 1.0));
        let mut list = ListView::new(PrimitiveListViewSkin::basic())
            .items(["Alpha", "Beta", "Gamma"])
            .item_height(20.0)
            .height(60.0);
        list.arrange(Rect::from_xywh(0.0, 0.0, 200.0, 60.0), &[]);
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let mut ctx = EventCtx {
            id,
            focus: &mut focus,
            capture: &mut capture,
            modifiers: vexa_core::Modifiers::default(),
            pointer: Point::new(10.0, 25.0),
            focused: false,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        list.event(
            &UiEvent::MouseDown {
                pos: Point::new(10.0, 25.0),
                button: MouseButton::Left,
            },
            &mut ctx,
        );
        assert_eq!(list.selected, Some(1));
    }
}