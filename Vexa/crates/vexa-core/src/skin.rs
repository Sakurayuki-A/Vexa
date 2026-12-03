use crate::color::Color;
use crate::geometry::Rect;
use crate::paint::PaintCtx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionState
{
    Normal,
    Hovered,
    Pressed,
    Disabled,
}

impl InteractionState
{
    pub fn resolve(disabled: bool, pressed: bool, hovered: bool) -> Self
    {
        if disabled
        {
            Self::Disabled
        }
        else if pressed
        {
            Self::Pressed
        }
        else if hovered
        {
            Self::Hovered
        }
        else
        {
            Self::Normal
        }
    }
}

pub trait ButtonSkin: 'static
{
    fn paint(&self, rect: Rect, state: InteractionState, ctx: &mut PaintCtx<'_>);
}

pub trait CheckboxSkin: 'static
{
    fn paint(&self, rect: Rect, state: InteractionState, checked: bool, ctx: &mut PaintCtx<'_>);
}

pub trait SliderSkin: 'static
{
    fn track_rect(&self, bounds: Rect) -> Rect;

    fn paint(&self, rect: Rect, state: InteractionState, value: f32, ctx: &mut PaintCtx<'_>);
}
pub trait RadioSkin: 'static
{
    fn paint(&self, rect: Rect, state: InteractionState, checked: bool, ctx: &mut PaintCtx<'_>);
}

pub trait SwitchSkin: 'static
{
    fn paint(&self, rect: Rect, state: InteractionState, on: bool, ctx: &mut PaintCtx<'_>);
}
pub trait TextBoxSkin: 'static
{
    fn paint(&self, rect: Rect, state: InteractionState, focused: bool, ctx: &mut PaintCtx<'_>);

    fn text_color(&self) -> Color;

    fn placeholder_color(&self) -> Color;

    fn cursor_color(&self) -> Color;

    fn selection_color(&self) -> Color
    {
        Color::rgba_u8(80, 160, 255, 150)
    }
}