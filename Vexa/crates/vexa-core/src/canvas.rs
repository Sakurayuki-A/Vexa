use crate::geometry::{Constraints, Point, Rect, Size};
use crate::widget::Widget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor
{
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
    Stretch,
}

impl Anchor
{
    fn placement(self, rect: Rect, size: Size) -> Rect
    {
        if self == Anchor::Stretch
        {
            return rect;
        }
        let (horizontal, vertical) = match self
        {
            Anchor::TopLeft => (0.0, 0.0),
            Anchor::TopCenter => (0.5, 0.0),
            Anchor::TopRight => (1.0, 0.0),
            Anchor::CenterLeft => (0.0, 0.5),
            Anchor::Center => (0.5, 0.5),
            Anchor::CenterRight => (1.0, 0.5),
            Anchor::BottomLeft => (0.0, 1.0),
            Anchor::BottomCenter => (0.5, 1.0),
            Anchor::BottomRight => (1.0, 1.0),
            Anchor::Stretch => (0.0, 0.0),
        };
        Rect::from_xywh(
            rect.min.x + (rect.width() - size.width) * horizontal,
            rect.min.y + (rect.height() - size.height) * vertical,
            size.width,
            size.height,
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CanvasSlot
{
    pub anchor: Anchor,
    pub offset: Point,
    pub size: Size,
}

#[derive(Default)]
pub struct Canvas
{
    pub slots: Vec<CanvasSlot>,
}

impl Canvas
{
    pub fn new() -> Self
    {
        Self { slots: Vec::new() }
    }

    pub fn slot(mut self, anchor: Anchor, size: Size) -> Self
    {
        self.slots.push(CanvasSlot {
            anchor,
            offset: Point::ZERO,
            size,
        });
        self
    }

    pub fn slot_at(mut self, anchor: Anchor, offset: Point, size: Size) -> Self
    {
        self.slots.push(CanvasSlot {
            anchor,
            offset,
            size,
        });
        self
    }

    fn slot_spec(&self, index: usize) -> CanvasSlot
    {
        self.slots.get(index).copied().unwrap_or(CanvasSlot {
            anchor: Anchor::Stretch,
            offset: Point::ZERO,
            size: Size::ZERO,
        })
    }
}

impl Widget for Canvas
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        index: usize,
        _pass: crate::widget::LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        let slot = self.slot_spec(index);
        match slot.anchor
        {
            Anchor::Stretch => Constraints::tight(constraints.max),
            _ => Constraints::tight(slot.size),
        }
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let child = child_sizes
            .iter()
            .copied()
            .fold(Size::ZERO, |acc, size| acc.max(size));
        let width = if constraints.has_bounded_width()
        {
            constraints.max.width
        }
        else
        {
            child.width
        };
        let height = if constraints.has_bounded_height()
        {
            constraints.max.height
        }
        else
        {
            child.height
        };
        constraints.constrain(Size::new(width, height))
    }

    fn arrange(&mut self, rect: Rect, child_sizes: &[Size]) -> Vec<Rect>
    {
        child_sizes
            .iter()
            .enumerate()
            .map(|(index, _)| {
                let slot = self.slot_spec(index);
                if slot.anchor == Anchor::Stretch
                {
                    rect
                }
                else
                {
                    slot.anchor
                        .placement(rect, slot.size)
                        .translate(slot.offset)
                }
            })
            .collect()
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
    fn anchors_child_to_bottom_right()
    {
        let mut tree = UiTree::new();
        let canvas = tree.add(Canvas::new().slot(Anchor::BottomRight, Size::new(80.0, 60.0)));
        let child = tree.add(Solid::new(Color::WHITE).size(10.0, 10.0));
        tree.add_child(canvas, child);
        tree.set_root(canvas);
        tree.layout(Constraints::tight(Size::new(480.0, 240.0)));
        assert_eq!(tree.node(child).rect.min, Point::new(400.0, 180.0));
        assert_eq!(tree.node(child).rect.size(), Size::new(80.0, 60.0));
    }
}