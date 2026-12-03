use crate::event::{EventResponse, MouseButton, UiEvent};
use crate::geometry::{Constraints, EdgeInsets, Rect, Size};
use crate::paint::PaintCtx;
use crate::skin::{ButtonSkin, CheckboxSkin, InteractionState, RadioSkin, SliderSkin, SwitchSkin};
use crate::widget::{EventCtx, Widget};

type ActionCallback = Box<dyn for<'a> FnMut(&mut EventCtx<'a>)>;

pub struct Button
{
    pub skin: Box<dyn ButtonSkin>,
    pub padding: EdgeInsets,
    pub min_height: f32,
    pub disabled: bool,
    hovered: bool,
    pressed: bool,
    bounds: Rect,
    on_click: Option<Box<dyn FnMut()>>,
    on_action: Option<ActionCallback>,
}

impl Button
{
    pub fn new(skin: impl ButtonSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            padding: EdgeInsets::symmetric(18.0, 9.0),
            min_height: 36.0,
            disabled: false,
            hovered: false,
            pressed: false,
            bounds: Rect::ZERO,
            on_click: None,
            on_action: None,
        }
    }

    pub fn skin(mut self, skin: impl ButtonSkin) -> Self
    {
        self.skin = Box::new(skin);
        self
    }

    pub fn padding(mut self, padding: EdgeInsets) -> Self
    {
        self.padding = padding;
        self
    }

    pub fn min_height(mut self, height: f32) -> Self
    {
        self.min_height = height;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self
    {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, callback: impl FnMut() + 'static) -> Self
    {
        self.on_click = Some(Box::new(callback));
        self
    }

    pub fn on_action(mut self, callback: impl FnMut(&mut EventCtx<'_>) + 'static) -> Self
    {
        self.on_action = Some(Box::new(callback));
        self
    }

    pub fn state(&self) -> InteractionState
    {
        InteractionState::resolve(self.disabled, self.pressed, self.hovered)
    }
}

impl Widget for Button
{
    fn child_constraints(
        &self,
        constraints: Constraints,
        _index: usize,
        _pass: crate::widget::LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        constraints.deflate(self.padding)
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let child = child_sizes.first().copied().unwrap_or(Size::ZERO);
        let size = Size::new(
            child.width + self.padding.horizontal(),
            (child.height + self.padding.vertical()).max(self.min_height),
        );
        constraints.constrain(size)
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        vec![rect.inset(self.padding)]
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, self.state(), ctx);
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        if self.disabled
        {
            return EventResponse::CONSUMED;
        }
        match event
        {
            UiEvent::MouseMove { .. } => {
                if !self.hovered
                {
                    self.hovered = true;
                    return EventResponse::PAINT;
                }
                EventResponse::NONE
            }
            UiEvent::MouseLeave => {
                self.hovered = false;
                self.pressed = false;
                EventResponse::PAINT
            }
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                self.pressed = true;
                ctx.capture_pointer();
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp {
                button: MouseButton::Left,
                ..
            } => {
                let clicked = self.pressed && self.bounds.contains(ctx.pointer);
                self.pressed = false;
                if clicked
                {
                    if let Some(action) = &mut self.on_action
                    {
                        action(ctx);
                    }
                    else if let Some(callback) = &mut self.on_click
                    {
                        callback();
                    }
                }
                EventResponse::CONSUMED.paint()
            }
            _ => EventResponse::NONE,
        }
    }

    fn focusable(&self) -> bool
    {
        !self.disabled
    }
}

pub struct Checkbox
{
    pub skin: Box<dyn CheckboxSkin>,
    pub checked: bool,
    pub disabled: bool,
    pub size: f32,
    hovered: bool,
    pressed: bool,
    bounds: Rect,
    on_change: Option<Box<dyn FnMut(bool)>>,
}

impl Checkbox
{
    pub fn new(skin: impl CheckboxSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            checked: false,
            disabled: false,
            size: 22.0,
            hovered: false,
            pressed: false,
            bounds: Rect::ZERO,
            on_change: None,
        }
    }

    pub fn skin(mut self, skin: impl CheckboxSkin) -> Self
    {
        self.skin = Box::new(skin);
        self
    }

    pub fn checked(mut self, checked: bool) -> Self
    {
        self.checked = checked;
        self
    }

    pub fn on_change(mut self, callback: impl FnMut(bool) + 'static) -> Self
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn set_checked(&mut self, checked: bool)
    {
        self.checked = checked;
    }

    pub fn state(&self) -> InteractionState
    {
        InteractionState::resolve(self.disabled, self.pressed, self.hovered)
    }
}

impl Widget for Checkbox
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::splat(self.size))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, self.state(), self.checked, ctx);
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        if self.disabled
        {
            return EventResponse::CONSUMED;
        }
        match event
        {
            UiEvent::MouseMove { .. } => {
                if !self.hovered
                {
                    self.hovered = true;
                    return EventResponse::PAINT;
                }
                EventResponse::NONE
            }
            UiEvent::MouseLeave => {
                self.hovered = false;
                self.pressed = false;
                EventResponse::PAINT
            }
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                self.pressed = true;
                ctx.capture_pointer();
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp {
                button: MouseButton::Left,
                ..
            } => {
                let clicked = self.pressed && self.bounds.contains(ctx.pointer);
                self.pressed = false;
                if clicked
                {
                    self.checked = !self.checked;
                    if let Some(callback) = &mut self.on_change
                    {
                        callback(self.checked);
                    }
                }
                EventResponse::CONSUMED.paint()
            }
            _ => EventResponse::NONE,
        }
    }

    fn focusable(&self) -> bool
    {
        !self.disabled
    }
}

pub struct Slider
{
    pub skin: Box<dyn SliderSkin>,
    pub value: f32,
    pub width: f32,
    pub height: f32,
    pub disabled: bool,
    dragging: bool,
    hovered: bool,
    bounds: Rect,
    on_change: Option<Box<dyn FnMut(f32)>>,
}

impl Slider
{
    pub fn new(skin: impl SliderSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            value: 0.0,
            width: 220.0,
            height: 24.0,
            disabled: false,
            dragging: false,
            hovered: false,
            bounds: Rect::ZERO,
            on_change: None,
        }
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

    pub fn value(mut self, value: f32) -> Self
    {
        self.value = value.clamp(0.0, 1.0);
        self
    }

    pub fn on_change(mut self, callback: impl FnMut(f32) + 'static) -> Self
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn set_value(&mut self, value: f32)
    {
        self.value = value.clamp(0.0, 1.0);
    }

    pub fn state(&self) -> InteractionState
    {
        InteractionState::resolve(self.disabled, self.dragging, self.hovered)
    }

    fn update_from_pointer(&mut self, x: f32) -> bool
    {
        let track = self.skin.track_rect(self.bounds);
        let value = ((x - track.min.x) / track.width()).clamp(0.0, 1.0);
        if (value - self.value).abs() > 0.0001
        {
            self.value = value;
            if let Some(callback) = &mut self.on_change
            {
                callback(value);
            }
            true
        }
        else
        {
            false
        }
    }
}

impl Widget for Slider
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, self.state(), self.value, ctx);
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        if self.disabled
        {
            return EventResponse::CONSUMED;
        }
        match event
        {
            UiEvent::MouseMove { .. } => {
                let mut response = EventResponse::NONE;
                if !self.hovered
                {
                    self.hovered = true;
                    response = EventResponse::PAINT;
                }
                if self.dragging && self.update_from_pointer(ctx.pointer.x)
                {
                    response = EventResponse::PAINT;
                }
                response
            }
            UiEvent::MouseLeave => {
                self.hovered = false;
                self.dragging = false;
                EventResponse::PAINT
            }
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                self.dragging = true;
                self.update_from_pointer(ctx.pointer.x);
                ctx.capture_pointer();
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp {
                button: MouseButton::Left,
                ..
            } => {
                self.dragging = false;
                EventResponse::CONSUMED.paint()
            }
            UiEvent::Wheel { delta } => {
                let step = delta.y * 0.0025;
                if step.abs() > f32::EPSILON
                {
                    let value = (self.value + step).clamp(0.0, 1.0);
                    if (value - self.value).abs() > 0.0001
                    {
                        self.value = value;
                        if let Some(callback) = &mut self.on_change
                        {
                            callback(value);
                        }
                        return EventResponse::CONSUMED.paint();
                    }
                }
                EventResponse::CONSUMED
            }
            _ => EventResponse::NONE,
        }
    }

    fn focusable(&self) -> bool
    {
        !self.disabled
    }
}

#[derive(Clone, Default)]
pub struct RadioGroup
{
    selected: std::rc::Rc<std::cell::Cell<Option<usize>>>,
}

impl RadioGroup
{
    pub fn new() -> Self
    {
        Self::default()
    }

    pub fn select(&self, index: usize)
    {
        self.selected.set(Some(index));
    }

    pub fn clear(&self)
    {
        self.selected.set(None);
    }

    pub fn selected(&self) -> Option<usize>
    {
        self.selected.get()
    }
}

pub struct RadioButton
{
    pub skin: Box<dyn RadioSkin>,
    pub checked: bool,
    pub disabled: bool,
    pub size: f32,
    pub group: Option<RadioGroup>,
    pub group_index: usize,
    hovered: bool,
    pressed: bool,
    bounds: Rect,
    on_change: Option<Box<dyn FnMut(bool)>>,
}

impl RadioButton
{
    pub fn new(skin: impl RadioSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            checked: false,
            disabled: false,
            size: 22.0,
            group: None,
            group_index: 0,
            hovered: false,
            pressed: false,
            bounds: Rect::ZERO,
            on_change: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self
    {
        self.checked = checked;
        if checked
        {
            if let Some(group) = &self.group
            {
                group.select(self.group_index);
            }
        }
        self
    }

    pub fn group(mut self, group: &RadioGroup, index: usize) -> Self
    {
        self.group = Some(group.clone());
        self.group_index = index;
        if group.selected() == Some(index)
        {
            self.checked = true;
        }
        self
    }

    pub fn on_change(mut self, callback: impl FnMut(bool) + 'static) -> Self
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn set_checked(&mut self, checked: bool)
    {
        if checked
        {
            if let Some(group) = &self.group
            {
                group.select(self.group_index);
            }
        }
        self.checked = checked;
    }

    pub fn is_checked(&self) -> bool
    {
        self.group
            .as_ref()
            .map(|group| group.selected() == Some(self.group_index))
            .unwrap_or(self.checked)
    }

    pub fn state(&self) -> InteractionState
    {
        InteractionState::resolve(self.disabled, self.pressed, self.hovered)
    }
}

impl Widget for RadioButton
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::splat(self.size))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, self.state(), self.is_checked(), ctx);
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        if self.disabled
        {
            return EventResponse::CONSUMED;
        }
        match event
        {
            UiEvent::MouseMove { .. } => {
                if !self.hovered
                {
                    self.hovered = true;
                    return EventResponse::PAINT;
                }
                EventResponse::NONE
            }
            UiEvent::MouseLeave => {
                self.hovered = false;
                self.pressed = false;
                EventResponse::PAINT
            }
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                self.pressed = true;
                ctx.capture_pointer();
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp {
                button: MouseButton::Left,
                ..
            } => {
                let clicked = self.pressed && self.bounds.contains(ctx.pointer);
                self.pressed = false;
                if clicked
                {
                    let checked = if self.group.is_some() {
                        true
                    } else {
                        !self.checked
                    };
                    if let Some(group) = &self.group
                    {
                        group.select(self.group_index);
                    }
                    self.checked = checked;
                    if let Some(callback) = &mut self.on_change
                    {
                        callback(checked);
                    }
                }
                EventResponse::CONSUMED.paint()
            }
            _ => EventResponse::NONE,
        }
    }

    fn focusable(&self) -> bool
    {
        !self.disabled
    }
}

pub struct ToggleSwitch
{
    pub skin: Box<dyn SwitchSkin>,
    pub on: bool,
    pub disabled: bool,
    pub width: f32,
    pub height: f32,
    hovered: bool,
    pressed: bool,
    bounds: Rect,
    on_change: Option<Box<dyn FnMut(bool)>>,
}

impl ToggleSwitch
{
    pub fn new(skin: impl SwitchSkin) -> Self
    {
        Self {
            skin: Box::new(skin),
            on: false,
            disabled: false,
            width: 44.0,
            height: 24.0,
            hovered: false,
            pressed: false,
            bounds: Rect::ZERO,
            on_change: None,
        }
    }

    pub fn on(mut self, on: bool) -> Self
    {
        self.on = on;
        self
    }

    pub fn on_change(mut self, callback: impl FnMut(bool) + 'static) -> Self
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn set_on(&mut self, on: bool)
    {
        self.on = on;
    }

    pub fn state(&self) -> InteractionState
    {
        InteractionState::resolve(self.disabled, self.pressed, self.hovered)
    }
}

impl Widget for ToggleSwitch
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        self.skin.paint(rect, self.state(), self.on, ctx);
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        if self.disabled
        {
            return EventResponse::CONSUMED;
        }
        match event
        {
            UiEvent::MouseMove { .. } => {
                if !self.hovered
                {
                    self.hovered = true;
                    return EventResponse::PAINT;
                }
                EventResponse::NONE
            }
            UiEvent::MouseLeave => {
                self.hovered = false;
                self.pressed = false;
                EventResponse::PAINT
            }
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                self.pressed = true;
                ctx.capture_pointer();
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp {
                button: MouseButton::Left,
                ..
            } => {
                let clicked = self.pressed && self.bounds.contains(ctx.pointer);
                self.pressed = false;
                if clicked
                {
                    self.on = !self.on;
                    if let Some(callback) = &mut self.on_change
                    {
                        callback(self.on);
                    }
                }
                EventResponse::CONSUMED.paint()
            }
            _ => EventResponse::NONE,
        }
    }

    fn focusable(&self) -> bool
    {
        !self.disabled
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::color::Color;
    use crate::geometry::{Constraints, Point, Size};
    use crate::primitive::{
        PrimitiveButtonSkin, PrimitiveCheckboxSkin, PrimitiveRadioSkin, PrimitiveSliderSkin,
    };
    use crate::tree::UiTree;
    use crate::widget::WidgetId;
    use std::cell::Cell;
    use std::rc::Rc;

    fn tight(width: f32, height: f32) -> Constraints
    {
        Constraints::tight(Size::new(width, height))
    }

    #[test]
    fn button_click_fires_once()
    {
        let clicks = Rc::new(Cell::new(0));
        let mut tree = UiTree::new();
        let counter = clicks.clone();
        let button = tree.add(
            Button::new(PrimitiveButtonSkin::uniform(Color::WHITE, 0.0)).on_click(move || {
                counter.set(counter.get() + 1);
            }),
        );
        tree.set_root(button);
        tree.layout(tight(120.0, 40.0));

        tree.dispatch(&UiEvent::MouseDown {
            pos: Point::new(20.0, 20.0),
            button: MouseButton::Left,
        });
        tree.dispatch(&UiEvent::MouseUp {
            pos: Point::new(20.0, 20.0),
            button: MouseButton::Left,
        });
        assert_eq!(clicks.get(), 1);
    }

    #[test]
    fn checkbox_toggles_on_click()
    {
        let mut checkbox = Checkbox::new(PrimitiveCheckboxSkin::basic());
        checkbox.arrange(Rect::from_xywh(0.0, 0.0, 40.0, 40.0), &[]);
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let mut ctx = EventCtx {
            id: WidgetId(0),
            focus: &mut focus,
            capture: &mut capture,
            modifiers: crate::event::Modifiers::default(),
            focused: false,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            pointer: Point::new(10.0, 10.0),
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        checkbox.event(
            &UiEvent::MouseDown {
                pos: Point::new(10.0, 10.0),
                button: MouseButton::Left,
            },
            &mut ctx,
        );
        checkbox.event(
            &UiEvent::MouseUp {
                pos: Point::new(10.0, 10.0),
                button: MouseButton::Left,
            },
            &mut ctx,
        );
        assert!(checkbox.checked);
    }

    #[test]
    fn slider_drag_updates_value()
    {
        let mut slider = Slider::new(PrimitiveSliderSkin::basic()).width(200.0);
        slider.arrange(Rect::from_xywh(0.0, 0.0, 200.0, 40.0), &[]);
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let mut ctx = EventCtx {
            id: WidgetId(0),
            focus: &mut focus,
            capture: &mut capture,
            modifiers: crate::event::Modifiers::default(),
            focused: false,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            pointer: Point::new(100.0, 20.0),
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        slider.event(
            &UiEvent::MouseDown {
                pos: Point::new(100.0, 20.0),
                button: MouseButton::Left,
            },
            &mut ctx,
        );
        assert!((slider.value - 0.5).abs() < 0.01);
    }

    #[test]
    fn slider_wheel_adjusts_and_consumes()
    {
        let mut slider = Slider::new(PrimitiveSliderSkin::basic())
            .width(200.0)
            .value(0.5);
        slider.arrange(Rect::from_xywh(0.0, 0.0, 200.0, 40.0), &[]);
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let mut ctx = EventCtx {
            id: WidgetId(0),
            focus: &mut focus,
            capture: &mut capture,
            modifiers: crate::event::Modifiers::default(),
            focused: false,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            pointer: Point::new(100.0, 20.0),
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        let response = slider.event(
            &UiEvent::Wheel {
                delta: Point::new(0.0, 48.0),
            },
            &mut ctx,
        );
        assert!(response.consumed);
        assert!((slider.value - 0.62).abs() < 0.01);
    }

    #[test]
    fn radio_group_is_mutually_exclusive()
    {
        let group = RadioGroup::new();
        let first = RadioButton::new(PrimitiveRadioSkin::basic()).group(&group, 0);
        let second = RadioButton::new(PrimitiveRadioSkin::basic()).group(&group, 1);

        assert!(!first.is_checked());
        assert!(!second.is_checked());

        group.select(1);
        assert!(!first.is_checked());
        assert!(second.is_checked());

        group.select(0);
        assert!(first.is_checked());
        assert!(!second.is_checked());
    }

    #[test]
    fn grouped_radio_click_selects_and_does_not_toggle_off()
    {
        let group = RadioGroup::new();
        let mut radio = RadioButton::new(PrimitiveRadioSkin::basic()).group(&group, 1);
        radio.arrange(Rect::from_xywh(0.0, 0.0, 22.0, 22.0), &[]);
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let mut ctx = EventCtx {
            id: WidgetId(0),
            focus: &mut focus,
            capture: &mut capture,
            modifiers: crate::event::Modifiers::default(),
            focused: false,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            pointer: Point::new(11.0, 11.0),
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        for _ in 0..2
        {
            radio.event(
                &UiEvent::MouseDown {
                    pos: Point::new(11.0, 11.0),
                    button: MouseButton::Left,
                },
                &mut ctx,
            );
            radio.event(
                &UiEvent::MouseUp {
                    pos: Point::new(11.0, 11.0),
                    button: MouseButton::Left,
                },
                &mut ctx,
            );
            assert!(radio.is_checked());
            assert_eq!(group.selected(), Some(1));
        }
    }
}