use vexa_core::{
    ChevronDirection, Color, Constraints, EventCtx, EventResponse, InteractionState, Key,
    MouseButton, PaintCtx, Point, Rect, Size, UiEvent, Widget,
};

use crate::{global, hash_text, TextLayout};

pub trait SpinBoxSkin: 'static
{
    fn paint(&self, rect: Rect, state: InteractionState, focused: bool, ctx: &mut PaintCtx<'_>);

    fn text_color(&self) -> Color;

    fn paint_arrows(
        &self,
        rect: Rect,
        up: Rect,
        down: Rect,
        hover_up: bool,
        hover_down: bool,
        ctx: &mut PaintCtx<'_>,
    );
}

pub struct PrimitiveSpinBoxSkin
{
    pub radius: f32,
    pub border_width: f32,
    pub idle_fill: Color,
    pub idle_border: Color,
    pub hover_border: Color,
    pub focus_border: Color,
    pub text: Color,
    pub arrow: Color,
    pub arrow_hover: Color,
    pub divider: Color,
}

impl PrimitiveSpinBoxSkin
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
            arrow: Color::BLACK,
            arrow_hover: Color::BLACK,
            divider: Color::hex_rgb(0xCCCCCC),
        }
    }
}

impl SpinBoxSkin for PrimitiveSpinBoxSkin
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

    fn paint_arrows(
        &self,
        _rect: Rect,
        up: Rect,
        down: Rect,
        hover_up: bool,
        hover_down: bool,
        ctx: &mut PaintCtx<'_>,
    )
    {
        let thickness = 1.0;
        let divider_y = up.max.y;
        ctx.line(
            Point::new(up.min.x, divider_y),
            Point::new(up.max.x, divider_y),
            thickness,
            self.divider,
        );
        let up_color = if hover_up { self.arrow_hover } else { self.arrow };
        let down_color = if hover_down
        {
            self.arrow_hover
        }
        else
        {
            self.arrow
        };
        let up_center = up.center();
        let down_center = down.center();
        ctx.chevron(up_center, ChevronDirection::Up, 4.0, 2.0, thickness, up_color);
        ctx.chevron(
            down_center,
            ChevronDirection::Down,
            4.0,
            2.0,
            thickness,
            down_color,
        );

    }
}

pub struct SpinBox
{
    pub skin: Box<dyn SpinBoxSkin>,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub decimals: usize,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub scale: f32,
    pub button_width: f32,
    focused: bool,
    hovered: bool,
    hover_up: bool,
    hover_down: bool,
    pressed_up: bool,
    pressed_down: bool,
    bounds: Rect,
    cached: Option<TextLayout>,
    cached_key: Option<(u64, u32, u32, u32)>,
    on_change: Option<Box<dyn FnMut(f64)>>,
}

impl SpinBox
{
    pub fn new(skin: impl SpinBoxSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            value: 0.0,
            min: -1_000_000.0,
            max: 1_000_000.0,
            step: 1.0,
            decimals: 0,
            width: 180.0,
            height: 36.0,
            font_size: 14.0,
            scale: 1.0,
            button_width: 24.0,
            focused: false,
            hovered: false,
            hover_up: false,
            hover_down: false,
            pressed_up: false,
            pressed_down: false,
            bounds: Rect::ZERO,
            cached: None,
            cached_key: None,
            on_change: None,
        }
    }

    pub fn value(mut self, value: f64) -> Self
    {
        self.value = value.clamp(self.min, self.max);
        self
    }

    pub fn range(mut self, min: f64, max: f64) -> Self
    {
        self.min = min;
        self.max = max;
        self.value = self.value.clamp(min, max);
        self
    }

    pub fn step(mut self, step: f64) -> Self
    {
        self.step = step;
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self
    {
        self.decimals = decimals;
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

    pub fn on_change(mut self, callback: impl FnMut(f64) + 'static) -> Self
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn set_value(&mut self, value: f64)
    {
        self.value = value.clamp(self.min, self.max);
        self.cached_key = None;
    }

    fn text(&self) -> String
    {
        format!("{:.*}", self.decimals, self.value)
    }

    fn up_rect(&self) -> Rect
    {
        Rect::from_xywh(
            self.bounds.max.x - self.button_width,
            self.bounds.min.y,
            self.button_width,
            self.bounds.height() * 0.5,
        )
    }

    fn down_rect(&self) -> Rect
    {
        Rect::from_xywh(
            self.bounds.max.x - self.button_width,
            self.bounds.min.y + self.bounds.height() * 0.5,
            self.button_width,
            self.bounds.height() * 0.5,
        )
    }

    fn state(&self) -> InteractionState
    {
        InteractionState::resolve(false, self.pressed_up || self.pressed_down, self.hovered)
    }

    fn apply_step(&mut self, delta: f64) -> bool
    {
        let next = (self.value + delta).clamp(self.min, self.max);
        if (next - self.value).abs() > 1e-9
        {
            self.value = next;
            self.cached_key = None;
            if let Some(callback) = &mut self.on_change
            {
                callback(self.value);
            }
            true
        }
        else
        {
            false
        }
    }
}

impl Widget for SpinBox
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let text = self.text();
        let key = (
            hash_text(&text),
            self.font_size.to_bits(),
            0,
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
            rect.min.x + 10.0,
            rect.min.y,
            (rect.width() - self.button_width - 16.0).max(1.0),
            rect.height(),
        );
        if let Some(layout) = &self.cached
        {
            ctx.push_clip(text_area);
            let offset = Point::new(
                text_area.min.x,
                text_area.min.y + (text_area.height() - layout.size.height) * 0.5,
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
            ctx.pop_clip();
        }
        self.skin.paint_arrows(
            rect,
            self.up_rect(),
            self.down_rect(),
            self.hover_up,
            self.hover_down,
            ctx,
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
                let hovered = self.bounds.contains(ctx.pointer);
                let hover_up = self.up_rect().contains(ctx.pointer);
                let hover_down = self.down_rect().contains(ctx.pointer);
                if hovered != self.hovered || hover_up != self.hover_up || hover_down != self.hover_down
                {
                    self.hovered = hovered;
                    self.hover_up = hover_up;
                    self.hover_down = hover_down;
                    EventResponse::PAINT
                }
                else
                {
                    EventResponse::NONE
                }
            }
            UiEvent::MouseLeave => {
                self.hovered = false;
                self.hover_up = false;
                self.hover_down = false;
                self.pressed_up = false;
                self.pressed_down = false;
                EventResponse::PAINT
            }
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                if self.up_rect().contains(ctx.pointer)
                {
                    self.pressed_up = true;
                    ctx.capture_pointer();
                    if self.apply_step(self.step)
                    {
                        return EventResponse::CONSUMED.layout();
                    }
                }
                else if self.down_rect().contains(ctx.pointer)
                {
                    self.pressed_down = true;
                    ctx.capture_pointer();
                    if self.apply_step(-self.step)
                    {
                        return EventResponse::CONSUMED.layout();
                    }
                }
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp { .. } => {
                self.pressed_up = false;
                self.pressed_down = false;
                EventResponse::CONSUMED.paint()
            }
            UiEvent::Wheel { delta } => {
                if self.apply_step(if delta.y > 0.0 { self.step } else { -self.step })
                {
                    EventResponse::CONSUMED.layout()
                }
                else
                {
                    EventResponse::CONSUMED
                }
            }
            UiEvent::KeyDown { key, .. } => match key
            {
                Key::ArrowUp => {
                    if self.apply_step(self.step)
                    {
                        EventResponse::LAYOUT
                    }
                    else
                    {
                        EventResponse::NONE
                    }
                }
                Key::ArrowDown => {
                    if self.apply_step(-self.step)
                    {
                        EventResponse::LAYOUT
                    }
                    else
                    {
                        EventResponse::NONE
                    }
                }
                _ => EventResponse::NONE,
            },
            _ => EventResponse::NONE,
        }
    }

    fn focusable(&self) -> bool
    {
        true
    }
}