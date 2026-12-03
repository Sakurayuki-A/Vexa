use crate::animation::{Easing, Tween};
use crate::color::Color;
use crate::geometry::{Constraints, Rect, Size};
use crate::paint::{BoxStyle, PaintCtx};
use crate::widget::Widget;

pub trait ProgressBarSkin: 'static
{
    fn paint(&self, rect: Rect, value: f32, ctx: &mut PaintCtx<'_>);
}

pub struct PrimitiveProgressBarSkin
{
    pub track: Color,
    pub fill: Color,
    pub radius: f32,
}

impl PrimitiveProgressBarSkin
{
    pub fn basic() -> Self
    {
        Self {
            track: Color::hex_rgb(0xE0E0E0),
            fill: Color::BLACK,
            radius: 0.0,
        }
    }
}

impl ProgressBarSkin for PrimitiveProgressBarSkin
{
    fn paint(&self, rect: Rect, value: f32, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(rect, BoxStyle::rounded(self.track, self.radius));
        let width = rect.width() * value.clamp(0.0, 1.0);
        if width > 0.0
        {
            ctx.rect(
                Rect::from_xywh(rect.min.x, rect.min.y, width, rect.height()),
                BoxStyle::rounded(self.fill, self.radius),
            );
        }
    }
}

pub struct ProgressBar
{
    pub skin: Box<dyn ProgressBarSkin>,
    pub value: f32,
    pub width: f32,
    pub height: f32,
    tween: Tween,
}

impl ProgressBar
{
    pub fn new(skin: impl ProgressBarSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            value: 0.0,
            width: 220.0,
            height: 8.0,
            tween: Tween::new(0.0),
        }
    }

    pub fn value(mut self, value: f32) -> Self
    {
        self.value = value.clamp(0.0, 1.0);
        self.tween.set(self.value);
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

    pub fn set_value(&mut self, value: f32)
    {
        self.value = value.clamp(0.0, 1.0);
        self.tween.set(self.value);
    }

    pub fn animate_to(&mut self, value: f32, duration: f32, easing: Easing)
    {
        let target = value.clamp(0.0, 1.0);
        self.tween.to(target, duration, easing);
        if !self.tween.is_animating()
        {
            self.value = target;
        }
    }

    pub fn is_animating(&self) -> bool
    {
        self.tween.is_animating()
    }
}

impl Widget for ProgressBar
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, self.value, ctx);
    }

    fn tick(&mut self, dt: f32) -> bool
    {
        let animating = self.tween.tick(dt);
        self.value = self.tween.value().clamp(0.0, 1.0);
        animating
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn value_is_clamped()
    {
        let bar = ProgressBar::new(PrimitiveProgressBarSkin::basic()).value(1.5);
        assert_eq!(bar.value, 1.0);
        let bar = ProgressBar::new(PrimitiveProgressBarSkin::basic()).value(-1.0);
        assert_eq!(bar.value, 0.0);
    }

    #[test]
    fn animated_value_eases_to_target()
    {
        let mut bar = ProgressBar::new(PrimitiveProgressBarSkin::basic());
        bar.animate_to(1.0, 1.0, Easing::Linear);
        assert!(bar.is_animating());
        assert!(bar.tick(0.5));
        assert!((bar.value - 0.5).abs() < 1e-4);
        assert!(!bar.tick(0.5));
        assert!((bar.value - 1.0).abs() < 1e-5);
    }
}