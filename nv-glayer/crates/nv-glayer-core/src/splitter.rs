use crate::color::Color;
use crate::event::{EventResponse, MouseButton, UiEvent};
use crate::geometry::{Axis, Constraints, Point, Rect, Size};
use crate::paint::{BoxStyle, PaintCtx};
use crate::widget::{EventCtx, LayoutPass, Widget};

pub trait SplitterSkin: 'static
{
    fn paint_bar(&self, rect: Rect, hovered: bool, dragging: bool, ctx: &mut PaintCtx<'_>);
}

pub struct PrimitiveSplitterSkin
{
    pub idle: Color,
    pub hovered: Color,
    pub dragging: Color,
}

impl PrimitiveSplitterSkin
{
    pub fn basic() -> Self
    {
        Self {
            idle: Color::hex_rgb(0xE0E0E0),
            hovered: Color::hex_rgb(0xA0A0A0),
            dragging: Color::hex_rgb(0x666666),
        }
    }
}

impl SplitterSkin for PrimitiveSplitterSkin
{
    fn paint_bar(&self, rect: Rect, hovered: bool, dragging: bool, ctx: &mut PaintCtx<'_>)
    {
        let color = if dragging
        {
            self.dragging
        }
        else if hovered
        {
            self.hovered
        }
        else
        {
            self.idle
        };
        ctx.rect(rect, BoxStyle::fill(color));
    }
}

pub struct Splitter
{
    pub skin: Box<dyn SplitterSkin>,
    pub axis: Axis,
    pub ratio: f32,
    pub min_first: f32,
    pub min_second: f32,
    pub thickness: f32,
    hovered: bool,
    dragging: bool,
    bounds: Rect,
    bar_rect: Rect,
    first_rect: Rect,
    second_rect: Rect,
    on_change: Option<Box<dyn FnMut(f32)>>,
}

impl Splitter
{
    pub fn new(skin: impl SplitterSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            axis: Axis::Horizontal,
            ratio: 0.5,
            min_first: 40.0,
            min_second: 40.0,
            thickness: 6.0,
            hovered: false,
            dragging: false,
            bounds: Rect::ZERO,
            bar_rect: Rect::ZERO,
            first_rect: Rect::ZERO,
            second_rect: Rect::ZERO,
            on_change: None,
        }
    }

    pub fn axis(mut self, axis: Axis) -> Self
    {
        self.axis = axis;
        self
    }

    pub fn ratio(mut self, ratio: f32) -> Self
    {
        self.ratio = ratio.clamp(0.0, 1.0);
        self
    }

    pub fn thickness(mut self, thickness: f32) -> Self
    {
        self.thickness = thickness.max(1.0);
        self
    }

    pub fn min_sizes(mut self, first: f32, second: f32) -> Self
    {
        self.min_first = first.max(0.0);
        self.min_second = second.max(0.0);
        self
    }

    pub fn on_change(mut self, callback: impl FnMut(f32) + 'static) -> Self
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    fn available(&self, rect: Rect) -> f32
    {
        match self.axis
        {
            Axis::Horizontal => (rect.width() - self.thickness).max(0.0),
            Axis::Vertical => (rect.height() - self.thickness).max(0.0),
        }
    }

    fn first_size(&self, available: f32) -> f32
    {
        let min = self.min_first.min(available);
        let max = (available - self.min_second).max(min);
        (available * self.ratio).clamp(min, max)
    }

    fn update_ratio(&mut self, point: Point) -> bool
    {
        let available = self.available(self.bounds);
        if available <= 0.0
        {
            return false;
        }
        let position = match self.axis
        {
            Axis::Horizontal => point.x - self.bounds.min.x,
            Axis::Vertical => point.y - self.bounds.min.y,
        };
        let min = (self.min_first / available).min(0.95);
        let max = (1.0 - self.min_second / available).max(min);
        let ratio = (position / available).clamp(min, max);
        if (ratio - self.ratio).abs() > 0.0001
        {
            self.ratio = ratio;
            if let Some(callback) = &mut self.on_change
            {
                callback(ratio);
            }
            true
        }
        else
        {
            false
        }
    }
}

impl Widget for Splitter
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        index: usize,
        _pass: LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        match self.axis
        {
            Axis::Horizontal => {
                if !constraints.has_bounded_width()
                {
                    return constraints;
                }
                let available = (constraints.max.width - self.thickness).max(0.0);
                if available <= 0.0
                {
                    return constraints;
                }
                let first = self.first_size(available);
                let width = if index == 0
                {
                    first
                }
                else
                {
                    (available - first).max(0.0)
                };
                Constraints::new(
                    Size::new(width, 0.0),
                    Size::new(width, constraints.max.height),
                )
            }
            Axis::Vertical => {
                if !constraints.has_bounded_height()
                {
                    return constraints;
                }
                let available = (constraints.max.height - self.thickness).max(0.0);
                if available <= 0.0
                {
                    return constraints;
                }
                let first = self.first_size(available);
                let height = if index == 0
                {
                    first
                }
                else
                {
                    (available - first).max(0.0)
                };
                Constraints::new(
                    Size::new(0.0, height),
                    Size::new(constraints.max.width, height),
                )
            }
        }
    }

    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let width = if constraints.has_bounded_width()
        {
            constraints.max.width
        }
        else
        {
            self.min_first + self.min_second + self.thickness
        };
        let height = if constraints.has_bounded_height()
        {
            constraints.max.height
        }
        else
        {
            self.min_first + self.min_second + self.thickness
        };
        constraints.constrain(Size::new(width, height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        let available = self.available(rect);
        let first = self.first_size(available);
        match self.axis
        {
            Axis::Horizontal => {
                self.bar_rect = Rect::from_xywh(
                    rect.min.x + first,
                    rect.min.y,
                    self.thickness,
                    rect.height(),
                );
                self.first_rect = Rect::from_xywh(rect.min.x, rect.min.y, first, rect.height());
                self.second_rect = Rect::from_xywh(
                    self.bar_rect.max.x,
                    rect.min.y,
                    (rect.width() - first - self.thickness).max(0.0),
                    rect.height(),
                );
            }
            Axis::Vertical => {
                self.bar_rect = Rect::from_xywh(
                    rect.min.x,
                    rect.min.y + first,
                    rect.width(),
                    self.thickness,
                );
                self.first_rect = Rect::from_xywh(rect.min.x, rect.min.y, rect.width(), first);
                self.second_rect = Rect::from_xywh(
                    rect.min.x,
                    self.bar_rect.max.y,
                    rect.width(),
                    (rect.height() - first - self.thickness).max(0.0),
                );
            }
        }
        vec![self.first_rect, self.second_rect]
    }

    fn paint(&self, _rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        if !self.bar_rect.is_empty()
        {
            self.skin
                .paint_bar(self.bar_rect, self.hovered, self.dragging, ctx);
        }
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::MouseMove { .. } => {
                let hovered = self.bar_rect.contains(ctx.pointer);
                let mut response = EventResponse::NONE;
                if hovered != self.hovered
                {
                    self.hovered = hovered;
                    response = EventResponse::PAINT;
                }
                if self.dragging && self.update_ratio(ctx.pointer)
                {
                    response = EventResponse::LAYOUT;
                }
                response
            }
            UiEvent::MouseLeave => {
                if self.hovered
                {
                    self.hovered = false;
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
                if self.bar_rect.contains(ctx.pointer)
                {
                    self.dragging = true;
                    ctx.capture_pointer();
                    EventResponse::CONSUMED.paint()
                }
                else
                {
                    EventResponse::NONE
                }
            }
            UiEvent::MouseUp { .. } => {
                if self.dragging
                {
                    self.dragging = false;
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
    use crate::color::Color;
    use crate::tree::UiTree;
    use crate::widget::Solid;

    #[test]
    fn drag_moves_divider()
    {
        let mut tree = UiTree::new();
        let splitter = tree.add(Splitter::new(PrimitiveSplitterSkin::basic()));
        let left = tree.add(Solid::new(Color::WHITE).size(10.0, 10.0));
        let right = tree.add(Solid::new(Color::WHITE).size(10.0, 10.0));
        tree.add_child(splitter, left);
        tree.add_child(splitter, right);
        tree.set_root(splitter);
        tree.layout(Constraints::tight(Size::new(480.0, 180.0)));
        let bar_x = tree.node(left).rect.max.x + 3.0;
        tree.dispatch(&UiEvent::MouseDown {
            pos: Point::new(bar_x, 90.0),
            button: MouseButton::Left,
        });
        tree.dispatch(&UiEvent::MouseMove {
            pos: Point::new(300.0, 90.0),
        });
        tree.layout(Constraints::tight(Size::new(480.0, 180.0)));
        assert!(tree.node(right).rect.min.x > 280.0);
    }
}