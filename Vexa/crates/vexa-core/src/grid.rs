use crate::geometry::{Constraints, Rect, Size};
use crate::widget::{LayoutPass, Widget};

#[derive(Clone, Copy, Debug)]
pub struct Grid
{
    pub columns: usize,
    pub spacing: Size,
}

impl Grid
{
    pub fn new(columns: usize) -> Self
    {
        Self {
            columns: columns.max(1),
            spacing: Size::ZERO,
        }
    }

    pub fn spacing(mut self, horizontal: f32, vertical: f32) -> Self
    {
        self.spacing = Size::new(horizontal, vertical);
        self
    }
}

impl Widget for Grid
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
        let columns = self.columns.max(1) as f32;
        if constraints.has_bounded_width()
        {
            let width = ((constraints.max.width - self.spacing.width * (columns - 1.0)) / columns)
                .max(1.0);
            Constraints::new(Size::new(width, 0.0), Size::new(width, constraints.max.height))
        }
        else
        {
            Constraints::new(Size::ZERO, constraints.max)
        }
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let columns = self.columns.max(1);
        let mut width = 0.0f32;
        let mut height = 0.0f32;
        for row in child_sizes.chunks(columns)
        {
            let row_height = row
                .iter()
                .map(|size| size.height)
                .fold(0.0, f32::max);
            height += row_height;
            let mut row_width = 0.0f32;
            for size in row
            {
                row_width += size.width + self.spacing.width;
            }
            row_width = (row_width - self.spacing.width).max(0.0);
            width = width.max(row_width);
        }
        let rows = child_sizes.len().div_ceil(columns);
        height += self.spacing.height * rows.saturating_sub(1) as f32;
        constraints.constrain(Size::new(width, height))
    }

    fn arrange(&mut self, rect: Rect, child_sizes: &[Size]) -> Vec<Rect>
    {
        let columns = self.columns.max(1);
        let cell_width = ((rect.width() - self.spacing.width * (columns - 1) as f32)
            / columns as f32)
            .max(1.0);
        let mut rects = vec![Rect::ZERO; child_sizes.len()];
        let mut y = rect.min.y;
        for (row_index, row) in child_sizes.chunks(columns).enumerate()
        {
            let row_height = row
                .iter()
                .map(|size| size.height)
                .fold(0.0, f32::max);
            for (column_index, size) in row.iter().enumerate()
            {
                let index = row_index * columns + column_index;
                rects[index] = Rect::from_xywh(
                    rect.min.x + column_index as f32 * (cell_width + self.spacing.width),
                    y + (row_height - size.height) * 0.5,
                    cell_width,
                    size.height,
                );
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
    fn places_two_rows()
    {
        let mut tree = UiTree::new();
        let grid = tree.add(Grid::new(3));
        let mut children = Vec::new();
        for _ in 0..5
        {
            let child = tree.add(Solid::new(crate::color::Color::WHITE).size(10.0, 10.0));
            tree.add_child(grid, child);
            children.push(child);
        }
        tree.set_root(grid);
        tree.layout(Constraints::tight(Size::new(300.0, 300.0)));
        assert_eq!(tree.node(children[0]).rect.min.y, 0.0);
        assert_eq!(tree.node(children[3]).rect.min.y, 10.0);
        assert_eq!(tree.node(children[0]).rect.width(), 100.0);
    }
}