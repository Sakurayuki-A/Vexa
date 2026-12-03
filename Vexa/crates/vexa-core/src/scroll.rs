use crate::color::Color;
use crate::event::{EventResponse, MouseButton, UiEvent};
use crate::geometry::{Axis, Constraints, Point, Rect, Size};
use crate::paint::{BoxStyle, PaintCtx};
use crate::widget::{EventCtx, LayoutPass, Widget};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollBarState
{
    Normal,
    Hovered,
    Dragging,
}

pub trait ScrollViewSkin: 'static
{
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>);

    fn paint_scrollbar(&self, rect: Rect, track: Rect, thumb: Rect, ctx: &mut PaintCtx<'_>);

    fn paint_scrollbar_state(
        &self,
        rect: Rect,
        track: Rect,
        thumb: Rect,
        _state: ScrollBarState,
        ctx: &mut PaintCtx<'_>,
    )
    {
        self.paint_scrollbar(rect, track, thumb, ctx);
    }

    fn scrollbar_width(&self) -> f32
    {
        6.0
    }

    fn scrollbar_inset(&self) -> f32
    {
        4.0
    }
}

pub struct PrimitiveScrollViewSkin
{
    pub track: Color,
    pub thumb: Color,
    pub thumb_hovered: Color,
    pub thumb_dragging: Color,
    pub radius: f32,
}

impl PrimitiveScrollViewSkin
{
    pub fn basic() -> Self
    {
        Self {
            track: Color::hex_rgb(0xE8E8E8),
            thumb: Color::hex_rgb(0x999999),
            thumb_hovered: Color::hex_rgb(0x7A7A7A),
            thumb_dragging: Color::hex_rgb(0x5C5C5C),
            radius: 0.0,
        }
    }
}

impl ScrollViewSkin for PrimitiveScrollViewSkin
{
    fn paint(&self, _rect: Rect, _ctx: &mut PaintCtx<'_>)
    {
    }

    fn paint_scrollbar(&self, _rect: Rect, track: Rect, thumb: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(track, BoxStyle::rounded(self.track, self.radius));
        ctx.rect(thumb, BoxStyle::rounded(self.thumb, self.radius));
    }

    fn paint_scrollbar_state(
        &self,
        _rect: Rect,
        track: Rect,
        thumb: Rect,
        state: ScrollBarState,
        ctx: &mut PaintCtx<'_>,
    )
    {
        let thumb_color = match state
        {
            ScrollBarState::Normal => self.thumb,
            ScrollBarState::Hovered => self.thumb_hovered,
            ScrollBarState::Dragging => self.thumb_dragging,
        };
        ctx.rect(track, BoxStyle::rounded(self.track, self.radius));
        ctx.rect(thumb, BoxStyle::rounded(thumb_color, self.radius));
    }
}

pub struct ScrollView
{
    pub skin: Box<dyn ScrollViewSkin>,
    pub axis: Axis,
    pub scroll: f32,
    content: f32,
    viewport: Rect,
    dragging: bool,
    hovered: bool,
}

impl ScrollView
{
    pub fn new(skin: impl ScrollViewSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            axis: Axis::Vertical,
            scroll: 0.0,
            content: 0.0,
            viewport: Rect::ZERO,
            dragging: false,
            hovered: false,
        }
    }

    pub fn axis(mut self, axis: Axis) -> Self
    {
        self.axis = axis;
        self
    }

    pub fn scroll(mut self, scroll: f32) -> Self
    {
        self.scroll = scroll.max(0.0);
        self
    }

    fn viewport_length(&self) -> f32
    {
        match self.axis
        {
            Axis::Vertical => self.viewport.height(),
            Axis::Horizontal => self.viewport.width(),
        }
    }

    fn max_scroll(&self) -> f32
    {
        (self.content - self.viewport_length()).max(0.0)
    }

    fn scrollbar_track(&self) -> Option<Rect>
    {
        if self.content <= self.viewport_length() + 0.5
        {
            return None;
        }
        let inset = self.skin.scrollbar_inset();
        let width = self.skin.scrollbar_width();
        Some(match self.axis
        {
            Axis::Vertical => Rect::from_xywh(
                self.viewport.max.x - inset - width,
                self.viewport.min.y + inset,
                width,
                (self.viewport.height() - inset * 2.0).max(1.0),
            ),
            Axis::Horizontal => Rect::from_xywh(
                self.viewport.min.x + inset,
                self.viewport.max.y - inset - width,
                (self.viewport.width() - inset * 2.0).max(1.0),
                width,
            ),
        })
    }

    fn scrollbar_thumb(&self, track: Rect) -> Rect
    {
        let viewport = self.viewport_length();
        let content = self.content.max(viewport);
        let ratio = if content > 0.0 { viewport / content } else { 1.0 };
        let track_length = match self.axis
        {
            Axis::Vertical => track.height(),
            Axis::Horizontal => track.width(),
        };
        let length = (track_length * ratio).max(20.0).min(track_length);
        let offset = if self.max_scroll() > 0.0
        {
            (self.scroll / self.max_scroll()) * (track_length - length)
        }
        else
        {
            0.0
        };
        match self.axis
        {
            Axis::Vertical => Rect::from_xywh(track.min.x, track.min.y + offset, track.width(), length),
            Axis::Horizontal => Rect::from_xywh(track.min.x + offset, track.min.y, length, track.height()),
        }
    }

    fn scroll_to_pointer(&mut self, point: Point)
    {
        let Some(track) = self.scrollbar_track()
        else
        {
            return;
        };
        let thumb = self.scrollbar_thumb(track);
        let max_scroll = self.max_scroll();
        if max_scroll <= 0.0
        {
            return;
        }
        let (track_length, thumb_length, coordinate) = match self.axis
        {
            Axis::Vertical => (track.height(), thumb.height(), point.y - track.min.y),
            Axis::Horizontal => (track.width(), thumb.width(), point.x - track.min.x),
        };
        if track_length <= thumb_length
        {
            return;
        }
        let offset = (coordinate - thumb_length * 0.5).clamp(0.0, track_length - thumb_length);
        self.scroll = offset / (track_length - thumb_length) * max_scroll;
    }
}

impl Widget for ScrollView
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
        match self.axis
        {
            Axis::Vertical => Constraints::new(
                Size::new(constraints.max.width, 0.0),
                Size::new(constraints.max.width, f32::INFINITY),
            ),
            Axis::Horizontal => Constraints::new(
                Size::new(0.0, constraints.max.height),
                Size::new(f32::INFINITY, constraints.max.height),
            ),
        }
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let child = child_sizes.first().copied().unwrap_or(Size::ZERO);
        self.content = match self.axis
        {
            Axis::Vertical => child.height,
            Axis::Horizontal => child.width,
        };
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

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.viewport = rect;
        self.scroll = self.scroll.clamp(0.0, self.max_scroll());
        match self.axis
        {
            Axis::Vertical => vec![Rect::from_xywh(
                rect.min.x,
                rect.min.y - self.scroll,
                rect.width(),
                self.content.max(rect.height()),
            )],
            Axis::Horizontal => vec![Rect::from_xywh(
                rect.min.x - self.scroll,
                rect.min.y,
                self.content.max(rect.width()),
                rect.height(),
            )],
        }
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, ctx);
    }

    fn paint_overlay(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        if let Some(track) = self.scrollbar_track()
        {
            let thumb = self.scrollbar_thumb(track);
            let state = if self.dragging
            {
                ScrollBarState::Dragging
            }
            else if self.hovered
            {
                ScrollBarState::Hovered
            }
            else
            {
                ScrollBarState::Normal
            };
            self.skin
                .paint_scrollbar_state(rect, track, thumb, state, ctx);
        }
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::Wheel { delta } => {
                let amount = match self.axis
                {
                    Axis::Vertical => delta.y,
                    Axis::Horizontal => delta.x,
                };
                let next = (self.scroll - amount).clamp(0.0, self.max_scroll());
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
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                if let Some(track) = self.scrollbar_track()
                {
                    if track.contains(ctx.pointer)
                    {
                        self.dragging = true;
                        self.hovered = true;
                        self.scroll_to_pointer(ctx.pointer);
                        ctx.capture_pointer();
                        return EventResponse::CONSUMED.layout();
                    }
                }
                EventResponse::NONE
            }
            UiEvent::MouseMove { pos, .. } => {
                let over = self
                    .scrollbar_track()
                    .map(|track| track.contains(*pos))
                    .unwrap_or(false);
                let mut response = EventResponse::NONE;
                if over != self.hovered
                {
                    self.hovered = over;
                    response = EventResponse::PAINT;
                }
                if self.dragging
                {
                    self.scroll_to_pointer(*pos);
                    response = EventResponse::LAYOUT;
                }
                response
            }
            UiEvent::MouseLeave => {
                let changed = self.hovered;
                self.hovered = false;
                self.dragging = false;
                if changed
                {
                    EventResponse::PAINT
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
                    EventResponse::CONSUMED.layout()
                }
                else
                {
                    EventResponse::NONE
                }
            }
            _ => EventResponse::NONE,
        }
    }

    fn clips_children(&self) -> bool
    {
        true
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::tree::UiTree;
    use crate::widget::Solid;

    #[test]
    fn wheel_scrolls_vertical_content()
    {
        let mut tree = UiTree::new();
        let scroll = tree.add(ScrollView::new(PrimitiveScrollViewSkin::basic()));
        let content = tree.add(Solid::new(Color::WHITE).size(200.0, 400.0));
        tree.add_child(scroll, content);
        tree.set_root(scroll);
        tree.layout(Constraints::tight(Size::new(200.0, 200.0)));

        tree.dispatch(&UiEvent::Wheel {
            delta: Point::new(0.0, -100.0),
        });
        tree.layout(Constraints::tight(Size::new(200.0, 200.0)));

        assert_eq!(tree.node(content).rect.min.y, -100.0);
    }

    #[test]
    fn nested_scroll_consumes_wheel()
    {
        let mut tree = UiTree::new();
        let outer = tree.add(ScrollView::new(PrimitiveScrollViewSkin::basic()));
        let column = tree.add(crate::layout::Column::new());
        let holder = tree.add(crate::layout::Sized::new(180.0, 100.0));
        let inner = tree.add(ScrollView::new(PrimitiveScrollViewSkin::basic()));
        let inner_content = tree.add(Solid::new(Color::WHITE).size(180.0, 400.0));
        let spacer = tree.add(Solid::new(Color::WHITE).size(180.0, 600.0));

        tree.add_child(outer, column);
        tree.add_child(column, holder);
        tree.add_child(holder, inner);
        tree.add_child(inner, inner_content);
        tree.add_child(column, spacer);
        tree.set_root(outer);
        tree.layout(Constraints::tight(Size::new(200.0, 200.0)));

        tree.dispatch(&UiEvent::MouseMove {
            pos: Point::new(90.0, 50.0),
        });
        tree.dispatch(&UiEvent::Wheel {
            delta: Point::new(0.0, -100.0),
        });
        tree.layout(Constraints::tight(Size::new(200.0, 200.0)));

        assert_eq!(tree.node(inner_content).rect.min.y, -100.0);
        assert_eq!(tree.node(column).rect.min.y, 0.0);

        tree.dispatch(&UiEvent::Wheel {
            delta: Point::new(0.0, -400.0),
        });
        tree.layout(Constraints::tight(Size::new(200.0, 200.0)));
        tree.dispatch(&UiEvent::Wheel {
            delta: Point::new(0.0, -100.0),
        });
        tree.layout(Constraints::tight(Size::new(200.0, 200.0)));

        assert_eq!(tree.node(inner_content).rect.min.y, -300.0);
        assert_eq!(tree.node(column).rect.min.y, 0.0);
    }
}