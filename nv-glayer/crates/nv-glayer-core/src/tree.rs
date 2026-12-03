use crate::event::{EventResponse, Modifiers, UiEvent};
use crate::geometry::{Constraints, Point, Rect, Size};
use crate::paint::{BlurRequest, DrawCommand, DrawList, LayeredPaint, PaintCtx};
use crate::widget::{EventCtx, LayoutPass, PopupRequest, Widget, WidgetId};

pub struct WidgetNode
{
    pub widget: Box<dyn Widget>,
    pub parent: Option<WidgetId>,
    pub children: Vec<WidgetId>,
    pub rect: Rect,
    pub desired: Size,
    pub layout_dirty: bool,
    pub paint_dirty: bool,
    pub last_constraints: Option<Constraints>,
}

struct PopupState
{
    widget: Box<dyn Widget>,
    anchor: WidgetId,
    rect: Rect,
    size: Size,
    offset: Point,
    modal: bool,
}

pub struct UiTree
{
    nodes: Vec<Option<WidgetNode>>,
    root: Option<WidgetId>,
    layout_dirty: bool,
    paint_dirty: bool,
    hovered: Option<WidgetId>,
    focused: Option<WidgetId>,
    captured: Option<WidgetId>,
    popup: Option<PopupState>,
    closed_popup_anchor: Option<WidgetId>,
    modifiers: Modifiers,
    now: f64,
}

impl UiTree
{
    pub fn new() -> Self
    {
        Self {
            nodes: Vec::new(),
            root: None,
            layout_dirty: true,
            paint_dirty: true,
            hovered: None,
            focused: None,
            captured: None,
            popup: None,
            closed_popup_anchor: None,
            modifiers: Modifiers::default(),
            now: 0.0,
        }
    }

    pub fn add(&mut self, widget: impl Widget + 'static) -> WidgetId
    {
        let id = WidgetId(self.nodes.len() as u32);
        self.nodes.push(Some(WidgetNode {
            widget: Box::new(widget),
            parent: None,
            children: Vec::new(),
            rect: Rect::ZERO,
            desired: Size::ZERO,
            layout_dirty: true,
            paint_dirty: true,
            last_constraints: None,
        }));
        self.layout_dirty = true;
        self.paint_dirty = true;
        id
    }

    pub fn add_child(&mut self, parent: WidgetId, child: WidgetId)
    {
        if parent == child
        {
            return;
        }
        if self.is_ancestor(child, parent)
        {
            return;
        }
        self.node_mut(child).parent = Some(parent);
        self.node_mut(parent).children.push(child);
        self.invalidate(parent, true);
    }

    fn is_ancestor(&self, ancestor: WidgetId, descendant: WidgetId) -> bool
    {
        let mut current = self.node_ref(descendant).parent;
        while let Some(id) = current
        {
            if id == ancestor
            {
                return true;
            }
            current = self.node_ref(id).parent;
        }
        false
    }

    pub fn set_root(&mut self, id: WidgetId)
    {
        self.node_mut(id).parent = None;
        self.root = Some(id);
        self.invalidate(id, true);
    }

    pub fn root(&self) -> Option<WidgetId>
    {
        self.root
    }

    pub fn node(&self, id: WidgetId) -> &WidgetNode
    {
        self.node_ref(id)
    }

    pub fn widget(&self, id: WidgetId) -> &dyn Widget
    {
        &*self.node_ref(id).widget
    }

    pub fn widget_mut(&mut self, id: WidgetId) -> &mut dyn Widget
    {
        &mut *self.node_mut(id).widget
    }

    pub fn len(&self) -> usize
    {
        self.nodes.iter().filter(|node| node.is_some()).count()
    }

    pub fn is_empty(&self) -> bool
    {
        self.len() == 0
    }

    pub fn mark_layout(&mut self)
    {
        for node in self.nodes.iter_mut().flatten()
        {
            node.layout_dirty = true;
            node.paint_dirty = true;
        }
        self.layout_dirty = true;
        self.paint_dirty = true;
    }

    pub fn mark_paint(&mut self)
    {
        self.paint_dirty = true;
    }

    pub fn poll(&mut self) -> bool
    {
        let mut changed = Vec::new();
        for (index, node) in self.nodes.iter_mut().enumerate()
        {
            if let Some(node) = node
            {
                if node.widget.poll()
                {
                    changed.push(WidgetId(index as u32));
                }
            }
        }
        for id in &changed
        {
            self.invalidate(*id, true);
        }
        !changed.is_empty()
    }

    pub fn invalidate(&mut self, id: WidgetId, layout: bool)
    {
        let mut current = Some(id);
        while let Some(node_id) = current
        {
            let node = self.node_mut(node_id);
            node.layout_dirty |= layout;
            node.paint_dirty = true;
            current = node.parent;
        }
        self.layout_dirty |= layout;
        self.paint_dirty = true;
    }

    pub fn needs_layout(&self) -> bool
    {
        self.layout_dirty
    }

    pub fn needs_paint(&self) -> bool
    {
        self.paint_dirty
    }

    pub fn hovered(&self) -> Option<WidgetId>
    {
        self.hovered
    }

    pub fn focused(&self) -> Option<WidgetId>
    {
        self.focused
    }

    pub fn captured(&self) -> Option<WidgetId>
    {
        self.captured
    }

    pub fn set_focus(&mut self, id: Option<WidgetId>)
    {
        self.focused = id;
    }

    pub fn set_time(&mut self, now: f64)
    {
        self.now = now;
    }

    pub fn popup_open(&self) -> bool
    {
        self.popup.is_some()
    }

    fn set_popup(&mut self, request: PopupRequest)
    {
        self.popup = Some(PopupState {
            widget: request.content,
            anchor: request.anchor,
            rect: Rect::ZERO,
            size: request.size,
            offset: request.offset,
            modal: request.modal,
        });
        self.layout_dirty = true;
        self.paint_dirty = true;
    }

    fn layout_popup(&mut self)
    {
        let Some((anchor, size, offset, modal)) = self
            .popup
            .as_ref()
            .map(|popup| (popup.anchor, popup.size, popup.offset, popup.modal))
        else
        {
            return;
        };
        let root_rect = self
            .root
            .map(|root| self.node_ref(root).rect)
            .unwrap_or(Rect::ZERO);
        if modal
        {
            if let Some(popup) = self.popup.as_mut()
            {
                popup.widget.measure(Constraints::tight(root_rect.size()), &[]);
                popup.widget.arrange(root_rect, &[]);
                popup.rect = root_rect;
            }
            return;
        }
        let anchor_rect = self.node_ref(anchor).rect;
        let mut rect = Rect::from_xywh(
            anchor_rect.min.x + offset.x,
            anchor_rect.max.y + offset.y,
            size.width,
            size.height,
        );
        if rect.max.x > root_rect.max.x
        {
            rect = rect.translate(Point::new(root_rect.max.x - rect.max.x, 0.0));
        }
        if rect.max.y > root_rect.max.y
        {
            rect = Rect::from_xywh(
                rect.min.x,
                anchor_rect.min.y - size.height - offset.y,
                size.width,
                size.height,
            );
        }
        if let Some(popup) = self.popup.as_mut()
        {
            popup.widget.measure(Constraints::tight(size), &[]);
            popup.widget.arrange(rect, &[]);
            popup.rect = rect;
        }
    }

    pub fn layout(&mut self, constraints: Constraints)
    {
        let Some(root) = self.root
        else
        {
            return;
        };
        let desired = self.measure_node(root, constraints);
        let size = Size::new(
            if constraints.has_bounded_width()
            {
                constraints.max.width
            }
            else
            {
                desired.width
            },
            if constraints.has_bounded_height()
            {
                constraints.max.height
            }
            else
            {
                desired.height
            },
        );
        self.arrange_node(root, Rect::from_origin_size(Point::ZERO, size));
        self.layout_popup();
        self.layout_dirty = false;
        self.paint_dirty = true;
    }

    fn measure_node(&mut self, id: WidgetId, constraints: Constraints) -> Size
    {
        let node = self.node_ref(id);
        if !node.layout_dirty && node.last_constraints == Some(constraints)
        {
            return node.desired;
        }
        let children = self.node_ref(id).children.clone();
        let flex: Vec<f32> = children
            .iter()
            .map(|child| self.node_ref(*child).widget.flex())
            .collect();

        let mut sizes = Vec::with_capacity(children.len());
        for (index, child) in children.iter().enumerate()
        {
            let child_constraints = self
                .node_ref(id)
                .widget
                .child_constraints(constraints, index, LayoutPass::First, &sizes, &flex);
            let size = self.measure_node(*child, child_constraints);
            sizes.push(size);
        }

        let needs_second = self.node_ref(id).widget.needs_second_pass()
            && flex.iter().any(|value| *value > 0.0);
        if needs_second
        {
            let first_sizes = sizes.clone();
            let mut second_sizes = Vec::with_capacity(children.len());
            for (index, child) in children.iter().enumerate()
            {
                let child_constraints = self.node_ref(id).widget.child_constraints(
                    constraints,
                    index,
                    LayoutPass::Second,
                    &first_sizes,
                    &flex,
                );
                second_sizes.push(self.measure_node(*child, child_constraints));
            }
            sizes = second_sizes;
        }

        let size = self.node_mut(id).widget.measure(constraints, &sizes);
        let node = self.node_mut(id);
        node.desired = size;
        node.last_constraints = Some(constraints);
        node.layout_dirty = false;
        size
    }

    fn arrange_node(&mut self, id: WidgetId, rect: Rect)
    {
        self.node_mut(id).rect = rect;
        let children = self.node_ref(id).children.clone();
        let sizes: Vec<Size> = children
            .iter()
            .map(|child| self.node_ref(*child).desired)
            .collect();
        let rects = self.node_mut(id).widget.arrange(rect, &sizes);
        for (child, child_rect) in children.iter().zip(rects)
        {
            self.arrange_node(*child, child_rect);
        }
    }

    pub fn paint(&mut self) -> DrawList
    {
        let mut list = DrawList::new();
        {
            let mut ctx = PaintCtx::new(&mut list);
            if let Some(root) = self.root
            {
                self.paint_node(root, &mut ctx);
            }
            if let Some(popup) = &self.popup
            {
                if popup.modal
                {
                    let root = self
                        .root
                        .map(|root| self.node_ref(root).rect)
                        .unwrap_or(popup.rect);
                    ctx.rect(
                        root,
                        crate::paint::BoxStyle::fill(crate::color::Color::linear(
                            0.0, 0.0, 0.0, 0.45,
                        )),
                    );
                }
                popup.widget.paint(popup.rect, &mut ctx);
            }
        }
        self.paint_dirty = false;
        list
    }

    pub fn paint_layered(&mut self) -> LayeredPaint
    {
        let list = self.paint();
        let commands = list.commands().to_vec();
        if let Some(index) = commands
            .iter()
            .position(|command| matches!(command, DrawCommand::BackgroundBlur { .. }))
        {
            let DrawCommand::BackgroundBlur {
                rect,
                strength,
                corner_radius,
            } = commands[index].clone()
            else
            {
                unreachable!()
            };
            LayeredPaint {
                base: DrawList::from_commands(commands[..index].to_vec()),
                blur: Some(BlurRequest {
                    rect,
                    strength,
                    corner_radius,
                }),
                overlay: DrawList::from_commands(commands[index + 1..].to_vec()),
            }
        }
        else
        {
            LayeredPaint {
                base: list,
                blur: None,
                overlay: DrawList::new(),
            }
        }
    }

    fn paint_node(&mut self, id: WidgetId, ctx: &mut PaintCtx<'_>)
    {
        if !self.node_ref(id).widget.visible()
        {
            return;
        }
        let rect = self.node_ref(id).rect;
        let clips = self.node_ref(id).widget.clips_children();
        if clips
        {
            ctx.push_clip(rect);
        }
        self.node_ref(id).widget.paint(rect, ctx);
        let children = self.node_ref(id).children.clone();
        for child in children
        {
            self.paint_node(child, ctx);
        }
        self.node_ref(id).widget.paint_overlay(rect, ctx);
        if clips
        {
            ctx.pop_clip();
        }
    }

    pub fn hit_test(&self, pos: Point) -> Option<WidgetId>
    {
        let root = self.root?;
        self.hit_node(root, pos, Rect::from_xywh(0.0, 0.0, f32::MAX, f32::MAX))
    }

    fn hit_node(&self, id: WidgetId, pos: Point, clip: Rect) -> Option<WidgetId>
    {
        let node = self.node_ref(id);
        if !node.widget.visible()
        {
            return None;
        }
        if !node.rect.contains(pos)
        {
            return None;
        }
        let clip = if node.widget.clips_children()
        {
            clip.intersect(node.rect)
        }
        else
        {
            clip
        };
        if !clip.contains(pos)
        {
            return None;
        }
        for child in node.children.iter().rev()
        {
            if let Some(hit) = self.hit_node(*child, pos, clip)
            {
                return Some(hit);
            }
        }
        Some(id)
    }

    fn dispatch_popup(&mut self, event: &UiEvent, pos: Point) -> EventResponse
    {
        let mut request = None;
        let UiTree {
            popup,
            focused,
            captured,
            modifiers,
            now,
            ..
        } = self;
        let Some(state) = popup.as_mut()
        else
        {
            return EventResponse::NONE;
        };
        let anchor = state.anchor;
        let mut ctx = EventCtx {
            id: anchor,
            focus: focused,
            capture: captured,
            modifiers: *modifiers,
            pointer: pos,
            focused: false,
            popup_anchor: Some(anchor),
            popup: &mut request,
            close_popup: false,
            request_layout: false,
            request_paint: false,
            now: *now,
        };
        let widget_response = state.widget.event(event, &mut ctx);
        let close = ctx.close_popup;
        let response = widget_response.merge(ctx.result());
        if close
        {
            popup.take();
        }
        let _ = request;
        response
    }

    pub fn dispatch(&mut self, event: &UiEvent) -> EventResponse
    {
        self.closed_popup_anchor = None;
        let mut inside_popup = false;
        let mut close_popup = false;
        let mut escape = false;
        if let Some(popup) = &self.popup
        {
            let pos = event_point(event);
            inside_popup = popup.rect.contains(pos);
            close_popup = !inside_popup && matches!(event, UiEvent::MouseDown { .. });
            escape = matches!(event, UiEvent::KeyDown { key: crate::event::Key::Escape, .. });
        }
        if inside_popup
        {
            let response = self.dispatch_popup(event, event_point(event));
            if response.request_paint || response.request_layout
            {
                self.paint_dirty = true;
            }
            if response.request_layout
            {
                self.layout_dirty = true;
            }
            if matches!(event, UiEvent::MouseDown { .. }) && response.consumed
            {
                self.popup = None;
                self.paint_dirty = true;
            }
            return response;
        }
        if escape
        {
            self.popup = None;
            self.paint_dirty = true;
            return EventResponse::NONE.paint();
        }
        if close_popup
        {
            self.closed_popup_anchor = self.popup.as_ref().map(|popup| popup.anchor);
            self.popup = None;
            self.paint_dirty = true;
        }
        match event
        {
            UiEvent::MouseMove { pos } => {
                let target = self.captured.or_else(|| self.hit_test(*pos));
                if self.hovered != target
                {
                    if let Some(old) = self.hovered
                    {
                        let response = self.send_to(old, &UiEvent::MouseLeave, *pos);
                        self.apply(old, response);
                    }
                    self.hovered = target;
                }
                match target
                {
                    Some(target) => self.send_and_apply(target, event, *pos),
                    None => EventResponse::NONE,
                }
            }
            UiEvent::MouseDown { pos, .. } => {
                let target = self.hit_test(*pos);
                if let Some(target) = target
                {
                    if self.node_ref(target).widget.focusable()
                    {
                        let previous = self.focused;
                        self.set_focus(Some(target));
                        if previous != Some(target)
                        {
                            if let Some(previous) = previous
                            {
                                self.send_and_apply(previous, &UiEvent::Focus(false), *pos);
                            }
                            self.send_and_apply(target, &UiEvent::Focus(true), *pos);
                        }
                    }
                    self.captured = Some(target);
                    self.send_and_apply(target, event, *pos)
                }
                else
                {
                    self.captured = None;
                    EventResponse::NONE
                }
            }
            UiEvent::MouseUp { pos, .. } => {
                let target = self.captured.or_else(|| self.hit_test(*pos));
                let response = match target
                {
                    Some(target) => self.send_to(target, event, *pos),
                    None => EventResponse::NONE,
                };
                self.captured = None;
                if let Some(target) = target
                {
                    self.apply(target, response);
                }
                response
            }
            UiEvent::Wheel { delta } => {
                let target = self.hovered.or_else(|| self.hit_test(Point::new(0.0, 0.0)));
                let response = match target
                {
                    Some(target) => self.send_to(target, event, Point::ZERO),
                    None => EventResponse::NONE,
                };
                let _ = delta;
                if let Some(target) = target
                {
                    self.apply(target, response);
                }
                response
            }
            UiEvent::KeyDown { key, modifiers, .. } => {
                if *key == crate::event::Key::Tab
                {
                    self.focus_next(modifiers.shift);
                    return EventResponse::NONE.paint();
                }
                match self.focused
                {
                    Some(target) => self.send_and_apply(target, event, Point::ZERO),
                    None => EventResponse::NONE,
                }
            }
            UiEvent::KeyUp { .. } => match self.focused
            {
                Some(target) => self.send_and_apply(target, event, Point::ZERO),
                None => EventResponse::NONE,
            },
            UiEvent::Text(_) | UiEvent::Ime(_) => match self.focused
            {
                Some(target) => self.send_and_apply(target, event, Point::ZERO),
                None => EventResponse::NONE,
            },
            UiEvent::Focus(focused) => {
                if *focused
                {
                    match self.focused
                    {
                        Some(target) => self.send_and_apply(target, event, Point::ZERO),
                        None => EventResponse::NONE,
                    }
                }
                else
                {
                    self.focused = None;
                    EventResponse::NONE.paint()
                }
            }
            UiEvent::MouseLeave => {
                let target = self.hovered;
                let response = match target
                {
                    Some(target) => self.send_to(target, event, Point::ZERO),
                    None => EventResponse::NONE,
                };
                self.hovered = None;
                if let Some(target) = target
                {
                    self.apply(target, response);
                }
                response
            }
        }
    }

    fn send_and_apply(&mut self, target: WidgetId, event: &UiEvent, pos: Point) -> EventResponse
    {
        let response = self.send_to(target, event, pos);
        self.apply(target, response);
        response
    }

    fn apply(&mut self, target: WidgetId, response: EventResponse)
    {
        if response.request_layout
        {
            self.invalidate(target, true);
        }
        if response.request_paint
        {
            self.paint_dirty = true;
        }
    }

    fn send_to(&mut self, target: WidgetId, event: &UiEvent, pos: Point) -> EventResponse
    {
        let mut path = Vec::new();
        let mut current = Some(target);
        while let Some(id) = current
        {
            path.push(id);
            current = self.node_ref(id).parent;
        }

        let mut response = EventResponse::NONE;
        let mut popup_request = None;
        let mut close_popup = false;
        let UiTree {
            nodes,
            focused,
            captured,
            closed_popup_anchor,
            modifiers,
            now,
            ..
        } = self;
        let popup_anchor = closed_popup_anchor.take();
        for id in path
        {
            let is_focused = *focused == Some(id);
            let node = nodes[id.index()].as_mut().unwrap();
            let mut ctx = EventCtx {
                id,
                focus: focused,
                capture: captured,
                modifiers: *modifiers,
                pointer: pos,
                focused: is_focused,
                popup_anchor,
                popup: &mut popup_request,
                close_popup: false,
                request_layout: false,
                request_paint: false,
                now: *now,
            };
            let widget_response = node.widget.event(event, &mut ctx);
            close_popup |= ctx.close_popup;
            response = response.merge(widget_response).merge(ctx.result());
            if response.consumed
            {
                break;
            }
        }
        if close_popup
        {
            self.popup = None;
        }
        if let Some(request) = popup_request
        {
            self.set_popup(request);
        }
        response
    }

    pub fn focus_order(&self) -> Vec<WidgetId>
    {
        let mut order = Vec::new();
        if let Some(root) = self.root
        {
            self.collect_focusable(root, &mut order);
        }
        order
    }

    fn collect_focusable(&self, id: WidgetId, order: &mut Vec<WidgetId>)
    {
        let node = self.node_ref(id);
        if !node.widget.visible()
        {
            return;
        }
        if node.widget.focusable()
        {
            order.push(id);
        }
        for child in &node.children
        {
            self.collect_focusable(*child, order);
        }
    }

    pub fn focus_next(&mut self, backward: bool)
    {
        let order = self.focus_order();
        if order.is_empty()
        {
            return;
        }
        let index = self
            .focused
            .and_then(|focused| order.iter().position(|id| *id == focused));
        let next = match index
        {
            Some(index) => {
                if backward
                {
                    (index + order.len() - 1) % order.len()
                }
                else
                {
                    (index + 1) % order.len()
                }
            }
            None => {
                if backward
                {
                    order.len() - 1
                }
                else
                {
                    0
                }
            }
        };
        let previous = self.focused;
        self.focused = Some(order[next]);
        if let Some(previous) = previous
        {
            self.send_to(previous, &UiEvent::Focus(false), Point::ZERO);
        }
        self.send_to(order[next], &UiEvent::Focus(true), Point::ZERO);
        self.paint_dirty = true;
    }

    pub fn tick(&mut self, dt: f32) -> bool
    {
        let mut dirty = false;
        let mut popup = None;
        for (index, node) in self.nodes.iter_mut().enumerate()
        {
            let Some(node) = node
            else
            {
                continue;
            };
            let id = WidgetId(index as u32);
            if node.widget.tick(dt)
            {
                dirty = true;
            }
            if let Some(mut request) = node.widget.tick_popup(dt, id)
            {
                request.anchor = id;
                popup = Some(request);
            }
        }
        if let Some(request) = popup
        {
            self.set_popup(request);
            dirty = true;
        }
        if dirty
        {
            self.paint_dirty = true;
        }
        dirty
    }

    fn node_ref(&self, id: WidgetId) -> &WidgetNode
    {
        self.nodes
            .get(id.index())
            .and_then(|node| node.as_ref())
            .expect("invalid widget id")
    }

    fn node_mut(&mut self, id: WidgetId) -> &mut WidgetNode
    {
        self.nodes
            .get_mut(id.index())
            .and_then(|node| node.as_mut())
            .expect("invalid widget id")
    }
}

fn event_point(event: &UiEvent) -> Point
{
    match event
    {
        UiEvent::MouseMove { pos }
        | UiEvent::MouseDown { pos, .. }
        | UiEvent::MouseUp { pos, .. } => *pos,
        _ => Point::ZERO,
    }
}

impl Default for UiTree
{
    fn default() -> Self
    {
        Self::new()
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::color::Color;
    use crate::event::MouseButton;
    use crate::layout::Column;
    use crate::widget::Solid;
    use std::cell::Cell;
    use std::rc::Rc;

    struct Counted
    {
        calls: Rc<Cell<u32>>,
        size: Size,
    }

    impl Widget for Counted
    {
        fn measure(&mut self, _constraints: Constraints, _child_sizes: &[Size]) -> Size
        {
            self.calls.set(self.calls.get() + 1);
            self.size
        }
    }

    fn column_tree() -> (UiTree, WidgetId, Vec<WidgetId>)
    {
        let mut tree = UiTree::new();
        let root = tree.add(Column::new().spacing(10.0));
        let mut children = Vec::new();
        for _ in 0..3
        {
            let solid = tree.add(Solid::new(Color::WHITE).size(100.0, 20.0));
            tree.add_child(root, solid);
            children.push(solid);
        }
        tree.set_root(root);
        (tree, root, children)
    }

    #[test]
    fn layout_stacks_column_children()
    {
        let (mut tree, root, children) = column_tree();
        tree.layout(Constraints::tight(Size::new(300.0, 300.0)));
        assert_eq!(tree.node(root).rect.size(), Size::new(300.0, 300.0));
        assert_eq!(tree.node(children[0]).rect.min, Point::new(0.0, 0.0));
        assert_eq!(tree.node(children[1]).rect.min.y, 30.0);
        assert_eq!(tree.node(children[2]).rect.min.y, 60.0);
        assert_eq!(tree.node(children[0]).rect.size(), Size::new(100.0, 20.0));
    }

    #[test]
    fn hit_test_finds_deepest_child()
    {
        let (mut tree, _, children) = column_tree();
        tree.layout(Constraints::tight(Size::new(300.0, 300.0)));
        assert_eq!(tree.hit_test(Point::new(50.0, 5.0)), Some(children[0]));
        assert_eq!(tree.hit_test(Point::new(50.0, 35.0)), Some(children[1]));
        assert_eq!(tree.hit_test(Point::new(500.0, 5.0)), None);
    }

    #[test]
    fn mouse_down_bubbles_and_captures()
    {
        let (mut tree, root, children) = column_tree();
        tree.layout(Constraints::tight(Size::new(300.0, 300.0)));
        let response = tree.dispatch(&UiEvent::MouseDown {
            pos: Point::new(10.0, 10.0),
            button: MouseButton::Left,
        });
        assert!(!response.request_layout);
        assert_eq!(tree.captured(), Some(children[0]));
        assert_eq!(tree.hit_test(Point::new(10.0, 10.0)), Some(children[0]));
        assert!(tree.node(root).children.contains(&children[0]));
        tree.dispatch(&UiEvent::MouseUp {
            pos: Point::new(10.0, 10.0),
            button: MouseButton::Left,
        });
        assert_eq!(tree.captured(), None);
    }

    #[test]
    fn invalidate_only_remeasures_dirty_subtree()
    {
        let mut tree = UiTree::new();
        let root = tree.add(Column::new());
        let calls_a = Rc::new(Cell::new(0));
        let calls_b = Rc::new(Cell::new(0));
        let a = tree.add(Counted {
            calls: calls_a.clone(),
            size: Size::new(10.0, 10.0),
        });
        let b = tree.add(Counted {
            calls: calls_b.clone(),
            size: Size::new(10.0, 10.0),
        });
        tree.add_child(root, a);
        tree.add_child(root, b);
        tree.set_root(root);
        let constraints = Constraints::tight(Size::new(100.0, 100.0));

        tree.layout(constraints);
        let a_calls = calls_a.get();
        let b_calls = calls_b.get();
        assert!(a_calls > 0);
        assert!(b_calls > 0);

        tree.layout(constraints);
        assert_eq!(calls_a.get(), a_calls);
        assert_eq!(calls_b.get(), b_calls);

        tree.invalidate(b, true);
        tree.layout(constraints);
        assert_eq!(calls_a.get(), a_calls);
        assert!(calls_b.get() > b_calls);
    }

    #[test]
    fn focus_order_skips_non_focusable()
    {
        let (tree, _, _) = column_tree();
        assert!(tree.focus_order().is_empty());
    }

    #[test]
    fn paint_layered_splits_background_blur()
    {
        let mut tree = UiTree::new();
        let root = tree.add(crate::widget::Panel::new(
            crate::paint::BoxStyle::fill(crate::color::Color::WHITE),
        ));
        let blur = tree.add(crate::widget::BackgroundBlur::new(10.0).size(100.0, 80.0));
        tree.add_child(root, blur);
        tree.set_root(root);
        tree.layout(Constraints::tight(Size::new(200.0, 200.0)));

        let layered = tree.paint_layered();
        assert!(layered.blur.is_some());
        assert!(!layered.base.commands().is_empty());
        assert!(layered.overlay.commands().is_empty());
    }
}