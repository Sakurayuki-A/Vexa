use crate::color::Color;
use crate::geometry::{Constraints, Rect, Size};
use crate::paint::{BoxStyle, PaintCtx};
use crate::widget::Widget;

pub struct Divider
{
    pub color: Color,
    pub thickness: f32,
    pub vertical: bool,
}

impl Divider
{
    pub fn new(color: Color) -> Self
    {
        Self {
            color,
            thickness: 1.0,
            vertical: false,
        }
    }

    pub fn thickness(mut self, thickness: f32) -> Self
    {
        self.thickness = thickness;
        self
    }

    pub fn vertical(mut self, vertical: bool) -> Self
    {
        self.vertical = vertical;
        self
    }
}

impl Widget for Divider
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let size = if self.vertical
        {
            Size::new(
                self.thickness,
                if constraints.has_bounded_height()
                {
                    constraints.max.height
                }
                else
                {
                    self.thickness
                },
            )
        }
        else
        {
            Size::new(
                if constraints.has_bounded_width()
                {
                    constraints.max.width
                }
                else
                {
                    self.thickness
                },
                self.thickness,
            )
        };
        constraints.constrain(size)
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(rect, BoxStyle::fill(self.color));
    }
}