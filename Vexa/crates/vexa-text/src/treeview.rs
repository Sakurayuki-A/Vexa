use std::collections::HashMap;

use vexa_core::{
    BoxStyle, ChevronDirection, Color, Constraints, EventCtx, EventResponse, MouseButton, PaintCtx,
    Point, Rect, Size, UiEvent, Widget,
};

use crate::{global, hash_text, TextLayout};

#[derive(Clone, Debug)]
pub struct TreeItem
{
    pub label: String,
    pub children: Vec<TreeItem>,
    pub expanded: bool,
}

impl TreeItem
{
    pub fn new(label: impl Into<String>) -> Self
    {
        Self {
            label: label.into(),
            children: Vec::new(),
            expanded: false,
        }
    }

    pub fn child(mut self, child: TreeItem) -> Self
    {
        self.children.push(child);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self
    {
        self.expanded = expanded;
        self
    }
}

pub trait TreeViewSkin: 'static
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>);

    fn paint_item(&self, rect: Rect, selected: bool, hovered: bool, ctx: &mut PaintCtx<'_>);

    fn text_color(&self, selected: bool) -> Color;

    fn arrow_color(&self) -> Color;

    fn paint_scrollbar(&self, rect: Rect, track: Rect, thumb: Rect, ctx: &mut PaintCtx<'_>);

    fn scrollbar_width(&self) -> f32
    {
        6.0
    }

    fn scrollbar_inset(&self) -> f32
    {
        2.0
    }
}

pub struct PrimitiveTreeViewSkin
{
    pub hovered: Color,
    pub selected: Color,
    pub text: Color,
    pub arrow: Color,
    pub track: Color,
    pub thumb: Color,
}

impl PrimitiveTreeViewSkin
{
    pub fn basic() -> Self
    {
        Self {
            hovered: Color::hex_rgb(0xF7F7F7),
            selected: Color::hex_rgb(0xEFEFEF),
            text: Color::BLACK,
            arrow: Color::hex_rgb(0x666666),
            track: Color::hex_rgb(0xE8E8E8),
            thumb: Color::hex_rgb(0x999999),
        }
    }
}

impl TreeViewSkin for PrimitiveTreeViewSkin
{
    fn paint(&self, _rect: Rect, _ctx: &mut PaintCtx<'_>)
    {
    }

    fn paint_item(&self, rect: Rect, selected: bool, hovered: bool, ctx: &mut PaintCtx<'_>)
    {
        let color = if selected
        {
            Some(self.selected)
        }
        else if hovered
        {
            Some(self.hovered)
        }
        else
        {
            None
        };
        if let Some(color) = color
        {
            ctx.rect(rect, BoxStyle::fill(color));
        }
    }

    fn text_color(&self, _selected: bool) -> Color
    {
        self.text
    }

    fn arrow_color(&self) -> Color
    {
        self.arrow
    }

    fn paint_scrollbar(&self, _rect: Rect, track: Rect, thumb: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(track, BoxStyle::fill(self.track));
        ctx.rect(thumb, BoxStyle::fill(self.thumb));
    }
}

struct FlatRow
{
    label: String,
    depth: usize,
    path: Vec<usize>,
    has_children: bool,
    expanded: bool,
}

pub struct TreeView
{
    pub skin: Box<dyn TreeViewSkin>,
    pub items: Vec<TreeItem>,
    pub selected: Option<Vec<usize>>,
    pub width: f32,
    pub height: f32,
    pub item_height: f32,
    pub indent: f32,
    pub font_size: f32,
    pub scale: f32,
    scroll: f32,
    hovered: Option<usize>,
    bounds: Rect,
    rows: Vec<FlatRow>,
    layouts: HashMap<usize, TextLayout>,
    cached_key: Option<(u64, u32, u32)>,
    on_select: Option<Box<dyn FnMut(Vec<usize>)>>,
}

impl TreeView
{
    pub fn new(skin: impl TreeViewSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            items: Vec::new(),
            selected: None,
            width: 280.0,
            height: 240.0,
            item_height: 26.0,
            indent: 16.0,
            font_size: 14.0,
            scale: 1.0,
            scroll: 0.0,
            hovered: None,
            bounds: Rect::ZERO,
            rows: Vec::new(),
            layouts: HashMap::new(),
            cached_key: None,
            on_select: None,
        }
    }

    pub fn items(mut self, items: Vec<TreeItem>) -> Self
    {
        self.items = items;
        self.cached_key = None;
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

    pub fn on_select(mut self, callback: impl FnMut(Vec<usize>) + 'static) -> Self
    {
        self.on_select = Some(Box::new(callback));
        self
    }

    fn max_scroll(&self) -> f32
    {
        (self.rows.len() as f32 * self.item_height - self.bounds.height()).max(0.0)
    }

    fn row_at(&self, point: Point) -> Option<usize>
    {
        if !self.bounds.contains(point)
        {
            return None;
        }
        let local = point.y - self.bounds.min.y + self.scroll;
        if local < 0.0
        {
            return None;
        }
        let index = (local / self.item_height) as usize;
        if index < self.rows.len()
        {
            Some(index)
        }
        else
        {
            None
        }
    }

    fn arrow_zone_end(&self, row: &FlatRow, rect: Rect) -> f32
    {
        rect.min.x + 8.0 + row.depth as f32 * self.indent + 14.0
    }

    fn scrollbar_track(&self) -> Option<Rect>
    {
        if self.rows.len() as f32 * self.item_height <= self.bounds.height() + 0.5
        {
            return None;
        }
        let inset = self.skin.scrollbar_inset();
        let width = self.skin.scrollbar_width();
        Some(Rect::from_xywh(
            self.bounds.max.x - inset - width,
            self.bounds.min.y + inset,
            width,
            (self.bounds.height() - inset * 2.0).max(1.0),
        ))
    }

    fn scrollbar_thumb(&self, track: Rect) -> Rect
    {
        let viewport = self.bounds.height();
        let content = (self.rows.len() as f32 * self.item_height).max(viewport);
        let ratio = if content > 0.0 { viewport / content } else { 1.0 };
        let length = (track.height() * ratio).max(20.0).min(track.height());
        let offset = if self.max_scroll() > 0.0
        {
            (self.scroll / self.max_scroll()) * (track.height() - length)
        }
        else
        {
            0.0
        };
        Rect::from_xywh(track.min.x, track.min.y + offset, track.width(), length)
    }
}

fn flatten(items: &[TreeItem], depth: usize, prefix: &mut Vec<usize>, rows: &mut Vec<FlatRow>)
{
    for (index, item) in items.iter().enumerate()
    {
        prefix.push(index);
        rows.push(FlatRow {
            label: item.label.clone(),
            depth,
            path: prefix.clone(),
            has_children: !item.children.is_empty(),
            expanded: item.expanded,
        });
        if item.expanded
        {
            flatten(&item.children, depth + 1, prefix, rows);
        }
        prefix.pop();
    }
}

fn hash_items(items: &[TreeItem], hash: &mut u64)
{
    for item in items
    {
        *hash = hash.rotate_left(1) ^ hash_text(&item.label) ^ if item.expanded { 1 } else { 2 };
        if item.expanded
        {
            hash_items(&item.children, hash);
        }
    }
}

fn toggle_at(items: &mut [TreeItem], path: &[usize]) -> bool
{
    let Some((&index, rest)) = path.split_first()
    else
    {
        return false;
    };
    let Some(item) = items.get_mut(index)
    else
    {
        return false;
    };
    if rest.is_empty()
    {
        if item.children.is_empty()
        {
            return false;
        }
        item.expanded = !item.expanded;
        true
    }
    else
    {
        toggle_at(&mut item.children, rest)
    }
}

impl Widget for TreeView
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let mut hash = 0u64;
        hash_items(&self.items, &mut hash);
        let key = (hash, self.font_size.to_bits(), self.scale.to_bits());
        if self.cached_key != Some(key)
        {
            let mut rows = Vec::new();
            let mut prefix = Vec::new();
            flatten(&self.items, 0, &mut prefix, &mut rows);
            self.rows = rows;
            self.layouts.clear();
            self.cached_key = Some(key);
        }
        let viewport = self.height.max(1.0);
        let content = self.rows.len() as f32 * self.item_height;
        let max_scroll = (content - viewport).max(0.0);
        let scroll = self.scroll.clamp(0.0, max_scroll);
        let start = (scroll / self.item_height).floor() as usize;
        let end = (((scroll + viewport) / self.item_height).ceil() as usize + 1)
            .min(self.rows.len());
        let mut missing = Vec::new();
        for index in start..end
        {
            if !self.layouts.contains_key(&index)
            {
                missing.push(index);
            }
        }
        if !missing.is_empty()
        {
            let mut system = global().lock().expect("text system poisoned");
            for index in missing
            {
                let layout = system.layout(
                    &self.rows[index].label,
                    self.font_size,
                    None,
                    self.scale.max(0.1),
                );
                self.layouts.insert(index, layout);
            }
        }
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        self.scroll = self.scroll.clamp(0.0, self.max_scroll());
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, ctx);
        if self.rows.is_empty()
        {
            return;
        }
        let scroll = self.scroll.clamp(0.0, self.max_scroll());
        let start = (scroll / self.item_height).floor() as usize;
        let end = (((scroll + rect.height()) / self.item_height).ceil() as usize).min(self.rows.len());
        ctx.push_clip(rect);
        for index in start..end
        {
            let row = &self.rows[index];
            let y = rect.min.y - scroll + index as f32 * self.item_height;
            let row_rect = Rect::from_xywh(rect.min.x, y, rect.width(), self.item_height);
            let selected = self.selected.as_ref() == Some(&row.path);
            self.skin
                .paint_item(row_rect, selected, self.hovered == Some(index), ctx);

            let arrow_x = rect.min.x + 8.0 + row.depth as f32 * self.indent + 5.0;
            let arrow_y = row_rect.center().y;
            if row.has_children
            {
                let color = self.skin.arrow_color();
                ctx.chevron(
                    Point::new(arrow_x, arrow_y),
                    if row.expanded
                    {
                        ChevronDirection::Down
                    }
                    else
                    {
                        ChevronDirection::Right
                    },
                    4.0,
                    2.0,
                    1.0,
                    color,
                );
            }

            if let Some(layout) = self.layouts.get(&index)
            {
                let offset = Point::new(
                    rect.min.x + 22.0 + row.depth as f32 * self.indent,
                    row_rect.min.y + (self.item_height - layout.size.height) * 0.5,
                );
                let color = self.skin.text_color(selected);
                for quad in &layout.quads
                {
                    ctx.image(
                        quad.rect.translate(offset),
                        quad.uv,
                        vexa_core::TextureId::GLYPH_ATLAS,
                        color,
                        0.0,
                    );
                }
            }
        }
        ctx.pop_clip();
    }

    fn paint_overlay(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        if let Some(track) = self.scrollbar_track()
        {
            let thumb = self.scrollbar_thumb(track);
            self.skin.paint_scrollbar(rect, track, thumb, ctx);
        }
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::Wheel { delta } => {
                let next = (self.scroll - delta.y).clamp(0.0, self.max_scroll());
                if (next - self.scroll).abs() > 0.0001
                {
                    self.scroll = next;
                    EventResponse::CONSUMED.layout()
                }
                else if self.max_scroll() > 0.0
                {
                    EventResponse::CONSUMED
                }
                else
                {
                    EventResponse::NONE
                }
            }
            UiEvent::MouseMove { .. } => {
                let hovered = self.row_at(ctx.pointer);
                if hovered != self.hovered
                {
                    self.hovered = hovered;
                    EventResponse::PAINT
                }
                else
                {
                    EventResponse::NONE
                }
            }
            UiEvent::MouseLeave => {
                if self.hovered.is_some()
                {
                    self.hovered = None;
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
                let Some(index) = self.row_at(ctx.pointer)
                else
                {
                    return EventResponse::NONE;
                };
                let row = &self.rows[index];
                if row.has_children && ctx.pointer.x <= self.arrow_zone_end(row, self.bounds)
                {
                    let path = row.path.clone();
                    if toggle_at(&mut self.items, &path)
                    {
                        self.cached_key = None;
                        return EventResponse::LAYOUT;
                    }
                    return EventResponse::NONE;
                }
                let path = row.path.clone();
                self.selected = Some(path.clone());
                if let Some(callback) = &mut self.on_select
                {
                    callback(path);
                }
                EventResponse::CONSUMED.paint()
            }
            _ => EventResponse::NONE,
        }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn toggle_expands_and_collapses()
    {
        let mut items = vec![TreeItem::new("Root")
            .expanded(true)
            .child(TreeItem::new("Child"))];
        assert!(toggle_at(&mut items, &[0]));
        assert!(!items[0].expanded);
        assert!(toggle_at(&mut items, &[0]));
        assert!(items[0].expanded);
    }

    #[test]
    fn flatten_follows_expansion()
    {
        let items = vec![TreeItem::new("Root")
            .expanded(true)
            .child(TreeItem::new("Child"))];
        let mut rows = Vec::new();
        flatten(&items, 0, &mut Vec::new(), &mut rows);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].depth, 1);
    }
}