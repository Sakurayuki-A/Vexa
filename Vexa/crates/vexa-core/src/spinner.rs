use crate::color::Color;
use crate::geometry::{Constraints, Point, Rect, Size};
use crate::paint::{BoxStyle, PaintCtx};
use crate::widget::Widget;

pub trait SpinnerSkin: 'static
{
    fn paint(&self, rect: Rect, angle: f32, ctx: &mut PaintCtx<'_>);
}

pub struct PrimitiveSpinnerSkin
{
    pub color: Color,
    pub dot_count: usize,
    pub dot_ratio: f32,
}

impl PrimitiveSpinnerSkin
{
    pub fn basic() -> Self
    {
        Self {
            color: Color::BLACK,
            dot_count: 8,
            dot_ratio: 0.22,
        }
    }
}

impl SpinnerSkin for PrimitiveSpinnerSkin
{
    fn paint(&self, rect: Rect, angle: f32, ctx: &mut PaintCtx<'_>)
    {
        let count = self.dot_count.max(1);
        let side = rect.width().min(rect.height());
        let dot = side * self.dot_ratio;
        let radius = (side - dot) * 0.5;
        let center = rect.center();
        let step = std::f32::consts::TAU / count as f32;
        for index in 0..count
        {
            let phase = angle + index as f32 * step;
            let alpha = 0.15 + 0.85 * (0.5 + 0.5 * phase.sin());
            let theta = index as f32 * step;
            let position = Point::new(
                center.x + theta.cos() * radius,
                center.y + theta.sin() * radius,
            );
            ctx.rect(
                Rect::from_xywh(
                    position.x - dot * 0.5,
                    position.y - dot * 0.5,
                    dot,
                    dot,
                ),
                BoxStyle::rounded(self.color.with_alpha(alpha), dot * 0.5),
            );
        }
    }
}

pub struct Spinner
{
    pub skin: Box<dyn SpinnerSkin>,
    pub size: f32,
    pub angle: f32,
    pub speed: f32,
}

impl Spinner
{
    pub fn new(skin: impl SpinnerSkin, size: f32) -> Self
    {
        Self {
            skin: Box::new(skin),
            size,
            angle: 0.0,
            speed: 4.0,
        }
    }

    pub fn speed(mut self, speed: f32) -> Self
    {
        self.speed = speed;
        self
    }
}

impl Widget for Spinner
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::splat(self.size))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, self.angle, ctx);
    }

    fn tick(&mut self, dt: f32) -> bool
    {
        self.angle = (self.angle + dt * self.speed) % std::f32::consts::TAU;
        true
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn tick_advances_angle()
    {
        let mut spinner = Spinner::new(PrimitiveSpinnerSkin::basic(), 20.0);
        assert!(spinner.tick(0.1));
        assert!(spinner.angle > 0.0);
    }
}