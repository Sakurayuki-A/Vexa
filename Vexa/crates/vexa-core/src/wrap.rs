use crate::geometry::{Constraints, Point, Rect, Size};
use crate::widget::{LayoutPass, Widget};

#[derive(Clone, Copy, Debug, Default)]
pub struct Wrap
{
    pub spacing: Size,
}

impl Wrap
{
    pub fn new() -> Self
    {
        Self::default()
    }

    pub fn spacing(mut self, horizontal: f32, vertical: f32) -> Self
    {
        self.spacing = Size::new(horizontal, vertical);
        self
    }

    fn rows(&self, sizes: &[Size], max_width: f32) -> Vec<(usize, usize, f32)>
    {
        let mut rows = Vec::new();
        let mut start = 0;
        let mut x = 0.0f32;
        let mut row_height = 0.0f32;
        for (index, size) in sizes.iter().enumerate()
        {
            if index > start && x + size.width > max_width
            {
                rows.push((start, index, row_height));
                start = index;
                x = 0.0;
                row_height = 0.0;
            }
            x += size.width + self.spacing.width;
            row_height = row_height.max(size.height);
        }
        if start < sizes.len()
        {
            rows.push((start, sizes.len(), row_height));
        }
        rows
    }
}

impl Widget for Wrap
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
        Constraints::new(Size::ZERO, constraints.max)
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let max_width = if constraints.has_bounded_width()
        {
            constraints.max.width
        }
        else
        {
            f32::INFINITY
        };
        let rows = self.rows(child_sizes, max_width);
        let mut width = 0.0f32;
        let mut height = 0.0f32;
        for (start, end, row_height) in &rows
        {
            let mut row_width = 0.0f32;
            for size in &child_sizes[*start..*end]
            {
                row_width += size.width + self.spacing.width;
            }
            row_width = (row_width - self.spacing.width).max(0.0);
            width = width.max(row_width);
            height += row_height;
        }
        height += self.spacing.height * rows.len().saturating_sub(1) as f32;
        constraints.constrain(Size::new(width, height))
    }

    fn arrange(&mut self, rect: Rect, child_sizes: &[Size]) -> Vec<Rect>
    {
        let rows = self.rows(child_sizes, rect.width());
        let mut rects = vec![Rect::ZERO; child_sizes.len()];
        let mut y = rect.min.y;
        for (start, end, row_height) in rows
        {
            let mut x = rect.min.x;
            for index in start..end
            {
                let size = child_sizes[index];
                rects[index] = Rect::from_origin_size(
                    Point::new(x, y + (row_height - size.height) * 0.5),
                    Size::new(size.width, size.height),
                );
                x += size.width + self.spacing.width;
            }
            y += row_height + self.spacing.height;
        }
        rects
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::tree::UiTree;
    use crate::widget::Solid;

    #[test]
    fn wraps_to_second_row()
    {
        let mut tree = UiTree::new();
        let wrap = tree.add(Wrap::new().spacing(0.0, 0.0));
        let mut children = Vec::new();
        for _ in 0..3
        {
            let child = tree.add(Solid::new(crate::color::Color::WHITE).size(40.0, 10.0));
            tree.add_child(wrap, child);
            children.push(child);
        }
        tree.set_root(wrap);
        tree.layout(Constraints::tight(Size::new(100.0, 100.0)));
        assert_eq!(tree.node(children[0]).rect.min.y, 0.0);
        assert_eq!(tree.node(children[1]).rect.min.y, 0.0);
        assert_eq!(tree.node(children[2]).rect.min.y, 10.0);
    }
}