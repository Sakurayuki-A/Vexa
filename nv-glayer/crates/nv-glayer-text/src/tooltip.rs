use vexa_core::{
    Color, Constraints, EventCtx, EventResponse, PaintCtx, Point, PopupRequest, Rect, Size, UiEvent,
    Widget, WidgetId,
};

use crate::{global, hash_text, TextLayout};

pub trait TooltipSkin: 'static
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>);

    fn text_color(&self) -> Color;
}

pub struct PrimitiveTooltipSkin
{
    pub fill: Color,
    pub border: Color,
    pub text: Color,
    pub radius: f32,
    pub border_width: f32,
}

impl PrimitiveTooltipSkin
{
    pub fn basic() -> Self
    {
        Self {
            fill: Color::WHITE,
            border: Color::hex_rgb(0x999999),
            text: Color::BLACK,
            radius: 0.0,
            border_width: 1.0,
        }
    }
}

impl TooltipSkin for PrimitiveTooltipSkin
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(
            rect,
            vexa_core::BoxStyle::rounded(self.fill, self.radius)
                .border(self.border_width, self.border),
        );
    }

    fn text_color(&self) -> Color
    {
        self.text
    }
}

pub struct TooltipPopup
{
    pub skin: Box<dyn TooltipSkin>,
    pub text: String,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub scale: f32,
    cached: Option<TextLayout>,
    cached_key: Option<(u64, u32, u32)>,
}

impl TooltipPopup
{
    pub fn new(skin: impl TooltipSkin, text: impl Into<String>) -> Self
    {
        Self {
            skin: Box::new(skin),
            text: text.into(),
            width: 220.0,
            height: 30.0,
            font_size: 12.0,
            scale: 1.0,
            cached: None,
            cached_key: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self
    {
        self.width = width;
        self
    }
}

impl Widget for TooltipPopup
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let key = (
            hash_text(&self.text),
            self.font_size.to_bits(),
            self.scale.to_bits(),
        );
        if self.cached_key != Some(key)
        {
            self.cached = Some(
                global()
                    .lock()
                    .expect("text system poisoned")
                    .layout(&self.text, self.font_size, None, self.scale.max(0.1)),
            );
            self.cached_key = Some(key);
        }
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, ctx);
        if let Some(layout) = &self.cached
        {
            let offset = Point::new(
                rect.min.x + 10.0,
                rect.min.y + (rect.height() - layout.size.height) * 0.5,
            );
            let color = self.skin.text_color();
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
}

pub struct Tooltip
{
    pub text: String,
    pub tip_width: f32,
    pub tip_height: f32,
    pub delay: f32,
    hovered: bool,
    elapsed: f32,
    shown: bool,
    bounds: Rect,
    pointer: Point,
}

impl Tooltip
{
    pub fn new(text: impl Into<String>) -> Self
    {
        Self {
            text: text.into(),
            tip_width: 220.0,
            tip_height: 30.0,
            delay: 0.45,
            hovered: false,
            elapsed: 0.0,
            shown: false,
            bounds: Rect::ZERO,
            pointer: Point::ZERO,
        }
    }

    pub fn tip_width(mut self, width: f32) -> Self
    {
        self.tip_width = width;
        self
    }

    pub fn delay(mut self, delay: f32) -> Self
    {
        self.delay = delay.max(0.0);
        self
    }
}

impl Widget for Tooltip
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        _index: usize,
        _pass: vexa_core::LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        constraints
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let child = child_sizes.first().copied().unwrap_or(Size::ZERO);
        constraints.constrain(child)
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        vec![rect]
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::MouseMove { pos } => {
                self.hovered = true;
                self.pointer = *pos;
                self.elapsed = 0.0;
                EventResponse::PAINT
            }
            UiEvent::MouseLeave => {
                self.hovered = false;
                self.elapsed = 0.0;
                self.shown = false;
                ctx.close_popup = true;
                EventResponse::PAINT
            }
            _ => EventResponse::NONE,
        }
    }

    fn tick(&mut self, _dt: f32) -> bool
    {
        self.hovered && !self.shown
    }

    fn tick_popup(&mut self, dt: f32, id: WidgetId) -> Option<PopupRequest>
    {
        if !self.hovered || self.shown
        {
            return None;
        }
        self.elapsed += dt;
        if self.elapsed < self.delay
        {
            return None;
        }
        self.shown = true;
        Some(PopupRequest {
            anchor: id,
            content: Box::new(
                TooltipPopup::new(PrimitiveTooltipSkin::basic(), self.text.clone())
                    .width(self.tip_width),
            ),
            size: Size::new(self.tip_width, self.tip_height),
            offset: Point::new(
                self.pointer.x - self.bounds.min.x + 12.0,
                self.pointer.y - self.bounds.max.y + 8.0,
            ),
            modal: false,
        })
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn delays_before_opening()
    {
        let mut ids = vexa_core::UiTree::new();
        let id = ids.add(vexa_core::Solid::new(Color::WHITE).size(1.0, 1.0));
        let mut tooltip = Tooltip::new("tip").delay(0.2);
        tooltip.arrange(Rect::from_xywh(0.0, 0.0, 100.0, 20.0), &[]);
        tooltip.hovered = true;
        assert!(tooltip.tick(0.1));
        assert!(tooltip.tick_popup(0.1, id).is_none());
        assert!(tooltip.tick_popup(0.15, id).is_some());
        assert!(!tooltip.tick(0.1));
    }

    #[test]
    fn popup_offset_follows_pointer()
    {
        let mut ids = vexa_core::UiTree::new();
        let id = ids.add(vexa_core::Solid::new(Color::WHITE).size(1.0, 1.0));
        let mut tooltip = Tooltip::new("tip").delay(0.0);
        tooltip.arrange(Rect::from_xywh(10.0, 20.0, 100.0, 20.0), &[]);
        tooltip.hovered = true;
        tooltip.pointer = Point::new(60.0, 30.0);

        let request = tooltip.tick_popup(0.0, id).expect("popup");
        assert_eq!(request.offset, Point::new(62.0, -2.0));
    }
}