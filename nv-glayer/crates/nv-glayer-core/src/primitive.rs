use crate::color::Color;
use crate::geometry::{Point, Rect};
use crate::paint::{BoxStyle, PaintCtx};
use crate::skin::{
    ButtonSkin, CheckboxSkin, InteractionState, RadioSkin, SliderSkin, SwitchSkin, TextBoxSkin,
};

pub struct PrimitiveButtonSkin
{
    pub normal: BoxStyle,
    pub hovered: BoxStyle,
    pub pressed: BoxStyle,
    pub disabled: BoxStyle,
}

impl PrimitiveButtonSkin
{
    pub fn new(normal: BoxStyle, hovered: BoxStyle, pressed: BoxStyle, disabled: BoxStyle) -> Self
    {
        Self {
            normal,
            hovered,
            pressed,
            disabled,
        }
    }

    pub fn uniform(fill: Color, radius: f32) -> Self
    {
        let style = BoxStyle::rounded(fill, radius);
        Self::new(style, style, style, style)
    }

    pub fn basic() -> Self
    {
        Self::new(
            outlined(Color::WHITE),
            outlined(Color::hex_rgb(0xF7F7F7)),
            outlined(Color::hex_rgb(0xEFEFEF)),
            outlined(Color::hex_rgb(0xFAFAFA)),
        )
    }

    fn resolve(&self, state: InteractionState) -> BoxStyle
    {
        match state
        {
            InteractionState::Normal => self.normal,
            InteractionState::Hovered => self.hovered,
            InteractionState::Pressed => self.pressed,
            InteractionState::Disabled => self.disabled,
        }
    }
}

impl ButtonSkin for PrimitiveButtonSkin
{
    fn paint(&self, rect: Rect, state: InteractionState, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(rect, self.resolve(state));
    }
}

pub struct PrimitiveCheckboxSkin
{
    pub radius: f32,
    pub border_width: f32,
    pub idle_fill: Color,
    pub idle_border: Color,
    pub hover_border: Color,
    pub checked_fill: Color,
    pub checked_border: Color,
    pub mark: Color,
}

impl PrimitiveCheckboxSkin
{
    pub fn basic() -> Self
    {
        Self {
            radius: 0.0,
            border_width: 1.0,
            idle_fill: Color::WHITE,
            idle_border: Color::hex_rgb(0x999999),
            hover_border: Color::BLACK,
            checked_fill: Color::BLACK,
            checked_border: Color::BLACK,
            mark: Color::WHITE,
        }
    }
}

impl CheckboxSkin for PrimitiveCheckboxSkin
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
        let style = if checked
        {
            BoxStyle::rounded(self.checked_fill, self.radius).border(self.border_width, border)
        }
        else
        {
            BoxStyle::rounded(self.idle_fill, self.radius).border(self.border_width, border)
        };
        ctx.rect(rect, style);

        if checked
        {
            let thickness = (rect.width() * 0.08).max(1.0);
            let a = Point::new(
                rect.min.x + rect.width() * 0.26,
                rect.min.y + rect.height() * 0.52,
            );
            let b = Point::new(
                rect.min.x + rect.width() * 0.44,
                rect.min.y + rect.height() * 0.72,
            );
            let c = Point::new(
                rect.min.x + rect.width() * 0.76,
                rect.min.y + rect.height() * 0.28,
            );
            ctx.line(a, b, thickness, self.mark);
            ctx.line(b, c, thickness, self.mark);
        }
    }
}

pub struct PrimitiveSliderSkin
{
    pub inset: f32,
    pub track_height: f32,
    pub track: Color,
    pub fill: Color,
    pub thumb: Color,
    pub thumb_hover: Color,
    pub thumb_width: f32,
    pub thumb_height: f32,
}

impl PrimitiveSliderSkin
{
    pub fn basic() -> Self
    {
        Self {
            inset: 10.0,
            track_height: 4.0,
            track: Color::hex_rgb(0xE0E0E0),
            fill: Color::BLACK,
            thumb: Color::BLACK,
            thumb_hover: Color::hex_rgb(0x333333),
            thumb_width: 6.0,
            thumb_height: 18.0,
        }
    }
}

impl SliderSkin for PrimitiveSliderSkin
{
    fn track_rect(&self, bounds: Rect) -> Rect
    {
        Rect::from_xywh(
            bounds.min.x + self.inset,
            bounds.center().y - self.track_height * 0.5,
            (bounds.width() - self.inset * 2.0).max(1.0),
            self.track_height,
        )
    }

    fn paint(&self, rect: Rect, state: InteractionState, value: f32, ctx: &mut PaintCtx<'_>)
    {
        let track = self.track_rect(rect);
        ctx.rect(track, BoxStyle::fill(self.track));

        let value = value.clamp(0.0, 1.0);
        let fill_width = track.width() * value;
        if fill_width > 0.0
        {
            ctx.rect(
                Rect::from_xywh(track.min.x, track.min.y, fill_width, track.height()),
                BoxStyle::fill(self.fill),
            );
        }

        let thumb = if matches!(state, InteractionState::Hovered | InteractionState::Pressed)
        {
            self.thumb_hover
        }
        else
        {
            self.thumb
        };
        let center_x = track.min.x + fill_width;
        let center_y = rect.center().y;
        ctx.rect(
            Rect::from_xywh(
                center_x - self.thumb_width * 0.5,
                center_y - self.thumb_height * 0.5,
                self.thumb_width,
                self.thumb_height,
            ),
            BoxStyle::fill(thumb),
        );
    }
}

pub struct PrimitiveRadioSkin
{
    pub border_width: f32,
    pub idle_fill: Color,
    pub idle_border: Color,
    pub hover_border: Color,
    pub checked_border: Color,
    pub dot: Color,
    pub dot_scale: f32,
}

impl PrimitiveRadioSkin
{
    pub fn basic() -> Self
    {
        Self {
            border_width: 1.0,
            idle_fill: Color::WHITE,
            idle_border: Color::hex_rgb(0x999999),
            hover_border: Color::BLACK,
            checked_border: Color::BLACK,
            dot: Color::BLACK,
            dot_scale: 0.45,
        }
    }
}

impl RadioSkin for PrimitiveRadioSkin
{
    fn paint(&self, rect: Rect, state: InteractionState, checked: bool, ctx: &mut PaintCtx<'_>)
    {
        let center = rect.center();
        let radius = rect.width().min(rect.height()) * 0.5;
        let circle = Rect::from_xywh(
            center.x - radius,
            center.y - radius,
            radius * 2.0,
            radius * 2.0,
        );
        let border = if checked
        {
            self.checked_border
        }
        else if matches!(state, InteractionState::Hovered | InteractionState::Pressed)
        {
            self.hover_border
        }
        else
        {
            self.idle_border
        };
        ctx.rect(
            circle,
            BoxStyle::rounded(self.idle_fill, radius).border(self.border_width, border),
        );
        if checked
        {
            let dot_radius = radius * self.dot_scale;
            ctx.rect(
                Rect::from_xywh(
                    center.x - dot_radius,
                    center.y - dot_radius,
                    dot_radius * 2.0,
                    dot_radius * 2.0,
                ),
                BoxStyle::rounded(self.dot, dot_radius),
            );
        }
    }
}

pub struct PrimitiveSwitchSkin
{
    pub track_off: Color,
    pub track_on: Color,
    pub knob_off: Color,
    pub knob_on: Color,
    pub knob_inset: f32,
}

impl PrimitiveSwitchSkin
{
    pub fn basic() -> Self
    {
        Self {
            track_off: Color::hex_rgb(0xCCCCCC),
            track_on: Color::BLACK,
            knob_off: Color::WHITE,
            knob_on: Color::WHITE,
            knob_inset: 3.0,
        }
    }
}

impl SwitchSkin for PrimitiveSwitchSkin
{
    fn paint(&self, rect: Rect, state: InteractionState, on: bool, ctx: &mut PaintCtx<'_>)
    {
        let radius = rect.height() * 0.5;
        let mut track = if on { self.track_on } else { self.track_off };
        if state == InteractionState::Disabled
        {
            track = track.with_alpha(0.5);
        }
        ctx.rect(rect, BoxStyle::rounded(track, radius));

        let knob_radius = (radius - self.knob_inset).max(1.0);
        let center_x = if on
        {
            rect.max.x - self.knob_inset - knob_radius
        }
        else
        {
            rect.min.x + self.knob_inset + knob_radius
        };
        let center_y = rect.center().y;
        let knob = if on { self.knob_on } else { self.knob_off };
        ctx.rect(
            Rect::from_xywh(
                center_x - knob_radius,
                center_y - knob_radius,
                knob_radius * 2.0,
                knob_radius * 2.0,
            ),
            BoxStyle::rounded(knob, knob_radius),
        );
    }
}

pub struct PrimitiveTextBoxSkin
{
    pub radius: f32,
    pub border_width: f32,
    pub idle_fill: Color,
    pub idle_border: Color,
    pub hover_border: Color,
    pub focus_border: Color,
    pub text: Color,
    pub placeholder: Color,
    pub cursor: Color,
}

impl PrimitiveTextBoxSkin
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
            cursor: Color::BLACK,
        }
    }
}

impl TextBoxSkin for PrimitiveTextBoxSkin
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
            BoxStyle::rounded(self.idle_fill, self.radius).border(self.border_width, border),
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

    fn cursor_color(&self) -> Color
    {
        self.cursor
    }
}

fn outlined(fill: Color) -> BoxStyle
{
    BoxStyle::rounded(fill, 0.0).border(1.0, Color::hex_rgb(0xCCCCCC))
}