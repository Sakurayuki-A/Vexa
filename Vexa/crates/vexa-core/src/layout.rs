use crate::event::{EventResponse, UiEvent};
use crate::geometry::{Align, Constraints, EdgeInsets, Point, Rect, Size};
use crate::paint::PaintCtx;
use crate::widget::{EventCtx, LayoutPass, Widget};

#[derive(Default)]
pub struct Column
{
    pub spacing: f32,
    pub cross: Align,
}

impl Column
{
    pub fn new() -> Self
    {
        Self::default()
    }

    pub fn spacing(mut self, spacing: f32) -> Self
    {
        self.spacing = spacing;
        self
    }

    pub fn cross(mut self, align: Align) -> Self
    {
        self.cross = align;
        self
    }

    fn width_constraints(&self, constraints: Constraints) -> Constraints
    {
        if self.cross == Align::Stretch && constraints.has_bounded_width()
        {
            Constraints::new(
                Size::new(constraints.max.width, 0.0),
                Size::new(constraints.max.width, constraints.max.height),
            )
        }
        else
        {
            Constraints::new(Size::ZERO, constraints.max)
        }
    }
}

impl Widget for Column
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        index: usize,
        pass: LayoutPass,
        sizes: &[Size],
        flex: &[f32],
    ) -> Constraints
    {
        let base = self.width_constraints(constraints);
        if pass == LayoutPass::First || !constraints.has_bounded_height()
        {
            return base;
        }
        let total_flex: f32 = flex.iter().sum();
        if total_flex <= 0.0 || flex.get(index).copied().unwrap_or(0.0) <= 0.0
        {
            return base;
        }
        let spacing = self.spacing * flex.len().saturating_sub(1) as f32;
        let fixed: f32 = sizes
            .iter()
            .enumerate()
            .filter(|(i, _)| flex.get(*i).copied().unwrap_or(0.0) <= 0.0)
            .map(|(_, size)| size.height)
            .sum();
        let remaining = (constraints.max.height - fixed - spacing).max(0.0);
        let height = remaining * flex[index] / total_flex;
        Constraints::new(
            Size::new(base.min.width, height),
            Size::new(base.max.width, height),
        )
    }

    fn needs_second_pass(&self) -> bool
    {
        true
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let width = if self.cross == Align::Stretch && constraints.has_bounded_width()
        {
            constraints.max.width
        }
        else
        {
            child_sizes
                .iter()
                .map(|size| size.width)
                .fold(0.0, f32::max)
        };
        let height = child_sizes.iter().map(|size| size.height).sum::<f32>()
            + self.spacing * child_sizes.len().saturating_sub(1) as f32;
        constraints.constrain(Size::new(width, height))
    }

    fn arrange(&mut self, rect: Rect, child_sizes: &[Size]) -> Vec<Rect>
    {
        let mut y = rect.min.y;
        let mut rects = Vec::with_capacity(child_sizes.len());
        for (index, size) in child_sizes.iter().enumerate()
        {
            let width = self.cross.size(rect.width(), size.width);
            let x = rect.min.x + self.cross.offset(rect.width(), width);
            rects.push(Rect::from_xywh(x, y, width, size.height));
            y += size.height;
            if index + 1 < child_sizes.len()
            {
                y += self.spacing;
            }
        }
        rects
    }
}

#[derive(Default)]
pub struct Row
{
    pub spacing: f32,
    pub cross: Align,
}

impl Row
{
    pub fn new() -> Self
    {
        Self::default()
    }

    pub fn spacing(mut self, spacing: f32) -> Self
    {
        self.spacing = spacing;
        self
    }

    pub fn cross(mut self, align: Align) -> Self
    {
        self.cross = align;
        self
    }

    fn height_constraints(&self, constraints: Constraints) -> Constraints
    {
        if self.cross == Align::Stretch && constraints.has_bounded_height()
        {
            Constraints::new(
                Size::new(0.0, constraints.max.height),
                Size::new(constraints.max.width, constraints.max.height),
            )
        }
        else
        {
            Constraints::new(Size::ZERO, constraints.max)
        }
    }
}

impl Widget for Row
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        index: usize,
        pass: LayoutPass,
        sizes: &[Size],
        flex: &[f32],
    ) -> Constraints
    {
        let base = self.height_constraints(constraints);
        if pass == LayoutPass::First || !constraints.has_bounded_width()
        {
            return base;
        }
        let total_flex: f32 = flex.iter().sum();
        if total_flex <= 0.0 || flex.get(index).copied().unwrap_or(0.0) <= 0.0
        {
            return base;
        }
        let spacing = self.spacing * flex.len().saturating_sub(1) as f32;
        let fixed: f32 = sizes
            .iter()
            .enumerate()
            .filter(|(i, _)| flex.get(*i).copied().unwrap_or(0.0) <= 0.0)
            .map(|(_, size)| size.width)
            .sum();
        let remaining = (constraints.max.width - fixed - spacing).max(0.0);
        let width = remaining * flex[index] / total_flex;
        Constraints::new(
            Size::new(width, base.min.height),
            Size::new(width, base.max.height),
        )
    }

    fn needs_second_pass(&self) -> bool
    {
        true
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let width = child_sizes.iter().map(|size| size.width).sum::<f32>()
            + self.spacing * child_sizes.len().saturating_sub(1) as f32;
        let height = if self.cross == Align::Stretch && constraints.has_bounded_height()
        {
            constraints.max.height
        }
        else
        {
            child_sizes
                .iter()
                .map(|size| size.height)
                .fold(0.0, f32::max)
        };
        constraints.constrain(Size::new(width, height))
    }

    fn arrange(&mut self, rect: Rect, child_sizes: &[Size]) -> Vec<Rect>
    {
        let mut x = rect.min.x;
        let mut rects = Vec::with_capacity(child_sizes.len());
        for (index, size) in child_sizes.iter().enumerate()
        {
            let height = self.cross.size(rect.height(), size.height);
            let y = rect.min.y + self.cross.offset(rect.height(), height);
            rects.push(Rect::from_xywh(x, y, size.width, height));
            x += size.width;
            if index + 1 < child_sizes.len()
            {
                x += self.spacing;
            }
        }
        rects
    }
}

pub struct Sized
{
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub color: crate::color::Color,
}

impl Sized
{
    pub fn new(width: f32, height: f32) -> Self
    {
        Self {
            width: Some(width),
            height: Some(height),
            color: crate::color::Color::TRANSPARENT,
        }
    }

    pub fn width(width: f32) -> Self
    {
        Self {
            width: Some(width),
            height: None,
            color: crate::color::Color::TRANSPARENT,
        }
    }

    pub fn height(height: f32) -> Self
    {
        Self {
            width: None,
            height: Some(height),
            color: crate::color::Color::TRANSPARENT,
        }
    }

    pub fn fill(mut self, color: crate::color::Color) -> Self
    {
        self.color = color;
        self
    }
}

impl Widget for Sized
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        _index: usize,
        _pass: LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        let mut min = constraints.min;
        let mut max = constraints.max;
        if let Some(width) = self.width
        {
            min.width = width;
            max.width = width;
        }
        if let Some(height) = self.height
        {
            min.height = height;
            max.height = height;
        }
        Constraints::new(min, max)
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let child = child_sizes.first().copied().unwrap_or(Size::ZERO);
        constraints.constrain(Size::new(
            self.width.unwrap_or(child.width),
            self.height.unwrap_or(child.height),
        ))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        vec![rect]
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        if self.color.a > 0.0
        {
            ctx.rect(rect, crate::paint::BoxStyle::fill(self.color));
        }
    }
}

pub struct Expand
{
    pub flex: f32,
}

impl Expand
{
    pub fn new() -> Self
    {
        Self { flex: 1.0 }
    }

    pub fn flex(mut self, flex: f32) -> Self
    {
        self.flex = flex;
        self
    }
}

impl Default for Expand
{
    fn default() -> Self
    {
        Self::new()
    }
}

impl Widget for Expand
{
    fn flex(&self) -> f32
    {
        self.flex
    }

    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::new(constraints.min.width, constraints.min.height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        vec![rect]
    }
}

#[derive(Default)]
pub struct Stack
{
    pub clip: bool,
}

impl Stack
{
    pub fn new() -> Self
    {
        Self::default()
    }

    pub fn clip(mut self, clip: bool) -> Self
    {
        self.clip = clip;
        self
    }
}

impl Widget for Stack
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        _index: usize,
        _pass: LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        Constraints::tight(constraints.max)
    }

    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(constraints.max)
    }

    fn arrange(&mut self, rect: Rect, child_sizes: &[Size]) -> Vec<Rect>
    {
        child_sizes.iter().map(|_| rect).collect()
    }

    fn clips_children(&self) -> bool
    {
        self.clip
    }
}

#[derive(Default)]
pub struct Padding
{
    pub edges: EdgeInsets,
}

impl Padding
{
    pub fn new(edges: EdgeInsets) -> Self
    {
        Self { edges }
    }
}

impl Widget for Padding
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        _index: usize,
        _pass: LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        constraints.deflate(self.edges)
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let child = child_sizes
            .iter()
            .copied()
            .fold(Size::ZERO, |acc, size| acc.max(size));
        constraints.constrain(Size::new(
            child.width + self.edges.horizontal(),
            child.height + self.edges.vertical(),
        ))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        vec![rect.inset(self.edges)]
    }
}

pub struct AlignBox
{
    pub align: Align,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl AlignBox
{
    pub fn new(align: Align) -> Self
    {
        Self {
            align,
            width: None,
            height: None,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self
    {
        self.width = Some(width);
        self.height = Some(height);
        self
    }
}

impl Widget for AlignBox
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        _index: usize,
        _pass: LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        let mut min = Size::ZERO;
        let mut max = constraints.max;
        if let Some(width) = self.width
        {
            min.width = width;
            max.width = width;
        }
        if let Some(height) = self.height
        {
            min.height = height;
            max.height = height;
        }
        Constraints::new(min, max)
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let child = child_sizes.first().copied().unwrap_or(Size::ZERO);
        constraints.constrain(Size::new(
            self.width.unwrap_or(child.width),
            self.height.unwrap_or(child.height),
        ))
    }

    fn arrange(&mut self, rect: Rect, child_sizes: &[Size]) -> Vec<Rect>
    {
        let child = child_sizes.first().copied().unwrap_or(Size::ZERO);
        let width = self.align.size(rect.width(), child.width);
        let height = self.align.size(rect.height(), child.height);
        vec![Rect::from_xywh(
            rect.min.x + self.align.offset(rect.width(), width),
            rect.min.y + self.align.offset(rect.height(), height),
            width,
            height,
        )]
    }
}

pub struct Hoverable
{
    pub hovered: bool,
    pub pressed: bool,
}

impl Hoverable
{
    pub fn new() -> Self
    {
        Self {
            hovered: false,
            pressed: false,
        }
    }
}

impl Default for Hoverable
{
    fn default() -> Self
    {
        Self::new()
    }
}

impl Widget for Hoverable
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(constraints.min)
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        vec![rect]
    }

    fn event(&mut self, event: &UiEvent, _ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::MouseMove { .. } => {
                if !self.hovered
                {
                    self.hovered = true;
                    return EventResponse::PAINT.paint();
                }
                EventResponse::NONE
            }
            UiEvent::MouseLeave => {
                if self.hovered
                {
                    self.hovered = false;
                    return EventResponse::PAINT.paint();
                }
                EventResponse::NONE
            }
            UiEvent::MouseDown { .. } => {
                self.pressed = true;
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp { .. } => {
                self.pressed = false;
                EventResponse::CONSUMED.paint()
            }
            _ => EventResponse::NONE,
        }
    }
}

pub fn fixed(width: f32, height: f32) -> Sized
{
    Sized::new(width, height)
}

pub fn spacer(space: f32) -> Sized
{
    Sized::new(space, space)
}

pub fn point(x: f32, y: f32) -> Point
{
    Point::new(x, y)
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::color::Color;
    use crate::tree::UiTree;
    use crate::widget::Solid;

    #[test]
    fn column_spacing_is_applied()
    {
        let mut tree = UiTree::new();
        let col = tree.add(Column::new().spacing(8.0));
        let a = tree.add(Solid::new(Color::WHITE).size(50.0, 10.0));
        let b = tree.add(Solid::new(Color::WHITE).size(50.0, 10.0));
        tree.add_child(col, a);
        tree.add_child(col, b);
        tree.set_root(col);
        tree.layout(Constraints::tight(Size::new(200.0, 200.0)));
        assert_eq!(tree.node(a).rect.min.y, 0.0);
        assert_eq!(tree.node(b).rect.min.y, 18.0);
    }

    #[test]
    fn expand_absorbs_remaining_space()
    {
        let mut tree = UiTree::new();
        let col = tree.add(Column::new());
        let top = tree.add(Solid::new(Color::WHITE).size(100.0, 20.0));
        let middle = tree.add(Expand::new());
        let bottom = tree.add(Solid::new(Color::WHITE).size(100.0, 20.0));
        tree.add_child(col, top);
        tree.add_child(col, middle);
        tree.add_child(col, bottom);
        tree.set_root(col);
        tree.layout(Constraints::tight(Size::new(300.0, 300.0)));
        assert_eq!(tree.node(top).rect.height(), 20.0);
        assert_eq!(tree.node(middle).rect.height(), 260.0);
        assert_eq!(tree.node(bottom).rect.min.y, 280.0);
        assert_eq!(tree.node(bottom).rect.height(), 20.0);
    }

    #[test]
    fn row_places_horizontally()
    {
        let mut tree = UiTree::new();
        let row = tree.add(Row::new().spacing(4.0));
        let a = tree.add(Solid::new(Color::WHITE).size(30.0, 10.0));
        let b = tree.add(Solid::new(Color::WHITE).size(30.0, 10.0));
        tree.add_child(row, a);
        tree.add_child(row, b);
        tree.set_root(row);
        tree.layout(Constraints::tight(Size::new(200.0, 100.0)));
        assert_eq!(tree.node(b).rect.min.x, 34.0);
    }
}