use vexa_core::{
    Color, Constraints, EdgeInsets, EventCtx, EventResponse, InteractionState, Key, MouseButton,
    PaintCtx, Point, Rect, Size, UiEvent, Widget,
};

use crate::{global, hash_text, TextLayout};

pub trait DialogSkin: 'static
{
    fn paint_panel(&self, rect: Rect, ctx: &mut PaintCtx<'_>);

    fn title_color(&self) -> Color;

    fn message_color(&self) -> Color;

    fn paint_button(
        &self,
        rect: Rect,
        state: InteractionState,
        primary: bool,
        ctx: &mut PaintCtx<'_>,
    );

    fn button_text_color(&self, primary: bool) -> Color;
}

pub struct PrimitiveDialogSkin
{
    pub fill: Color,
    pub border: Color,
    pub title: Color,
    pub message: Color,
    pub radius: f32,
    pub border_width: f32,
    pub primary_fill: Color,
    pub primary_hover: Color,
    pub primary_pressed: Color,
    pub primary_text: Color,
    pub secondary_fill: Color,
    pub secondary_hover: Color,
    pub secondary_pressed: Color,
    pub secondary_border: Color,
    pub secondary_text: Color,
}

impl PrimitiveDialogSkin
{
    pub fn basic() -> Self
    {
        Self {
            fill: Color::WHITE,
            border: Color::hex_rgb(0xCCCCCC),
            title: Color::BLACK,
            message: Color::hex_rgb(0x444444),
            radius: 0.0,
            border_width: 1.0,
            primary_fill: Color::BLACK,
            primary_hover: Color::hex_rgb(0x222222),
            primary_pressed: Color::hex_rgb(0x333333),
            primary_text: Color::WHITE,
            secondary_fill: Color::WHITE,
            secondary_hover: Color::hex_rgb(0xF5F5F5),
            secondary_pressed: Color::hex_rgb(0xEEEEEE),
            secondary_border: Color::hex_rgb(0x999999),
            secondary_text: Color::BLACK,
        }
    }
}

impl DialogSkin for PrimitiveDialogSkin
{
    fn paint_panel(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(
            rect,
            vexa_core::BoxStyle::rounded(self.fill, self.radius)
                .border(self.border_width, self.border),
        );
    }

    fn title_color(&self) -> Color
    {
        self.title
    }

    fn message_color(&self) -> Color
    {
        self.message
    }

    fn paint_button(
        &self,
        rect: Rect,
        state: InteractionState,
        primary: bool,
        ctx: &mut PaintCtx<'_>,
    )
    {
        if primary
        {
            let fill = match state
            {
                InteractionState::Hovered => self.primary_hover,
                InteractionState::Pressed => self.primary_pressed,
                _ => self.primary_fill,
            };
            ctx.rect(rect, vexa_core::BoxStyle::fill(fill));
        }
        else
        {
            let fill = match state
            {
                InteractionState::Hovered => self.secondary_hover,
                InteractionState::Pressed => self.secondary_pressed,
                _ => self.secondary_fill,
            };
            ctx.rect(
                rect,
                vexa_core::BoxStyle::fill(fill)
                    .border(1.0, self.secondary_border),
            );
        }
    }

    fn button_text_color(&self, primary: bool) -> Color
    {
        if primary
        {
            self.primary_text
        }
        else
        {
            self.secondary_text
        }
    }
}

pub struct Dialog
{
    pub skin: Box<dyn DialogSkin>,
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub cancel_label: String,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub scale: f32,
    hovered: Option<usize>,
    pressed: Option<usize>,
    bounds: Rect,
    title_layout: Option<TextLayout>,
    message_layout: Option<TextLayout>,
    confirm_layout: Option<TextLayout>,
    cancel_layout: Option<TextLayout>,
    cached_key: Option<(u64, u32, u32)>,
    on_confirm: Option<Box<dyn FnMut()>>,
    on_cancel: Option<Box<dyn FnMut()>>,
}

impl Dialog
{
    pub fn new(skin: impl DialogSkin, title: impl Into<String>, message: impl Into<String>) -> Self
    {
        Self {
            skin: Box::new(skin),
            title: title.into(),
            message: message.into(),
            confirm_label: "OK".to_string(),
            cancel_label: "Cancel".to_string(),
            width: 420.0,
            height: 220.0,
            font_size: 14.0,
            scale: 1.0,
            hovered: None,
            pressed: None,
            bounds: Rect::ZERO,
            title_layout: None,
            message_layout: None,
            confirm_layout: None,
            cancel_layout: None,
            cached_key: None,
            on_confirm: None,
            on_cancel: None,
        }
    }

    pub fn confirm(mut self, label: impl Into<String>, callback: impl FnMut() + 'static) -> Self
    {
        self.confirm_label = label.into();
        self.on_confirm = Some(Box::new(callback));
        self.cached_key = None;
        self
    }

    pub fn cancel(mut self, label: impl Into<String>, callback: impl FnMut() + 'static) -> Self
    {
        self.cancel_label = label.into();
        self.on_cancel = Some(Box::new(callback));
        self.cached_key = None;
        self
    }

    pub fn width(mut self, width: f32) -> Self
    {
        self.width = width;
        self.cached_key = None;
        self
    }

    pub fn height(mut self, height: f32) -> Self
    {
        self.height = height;
        self
    }

    fn panel_rect(&self, rect: Rect) -> Rect
    {
        let width = self.width.min(rect.width() - 32.0).max(120.0);
        let height = self.height.min(rect.height() - 32.0).max(100.0);
        Rect::from_xywh(
            rect.center().x - width * 0.5,
            rect.center().y - height * 0.5,
            width,
            height,
        )
    }

    fn button_rects(&self, panel: Rect) -> (Rect, Rect)
    {
        let button_width = 100.0;
        let button_height = 34.0;
        let gap = 10.0;
        let margin = 20.0;
        let y = panel.max.y - margin - button_height;
        let confirm = Rect::from_xywh(
            panel.max.x - margin - button_width,
            y,
            button_width,
            button_height,
        );
        let cancel = Rect::from_xywh(
            confirm.min.x - gap - button_width,
            y,
            button_width,
            button_height,
        );
        (cancel, confirm)
    }

    fn button_at(&self, point: Point) -> Option<usize>
    {
        let panel = self.panel_rect(self.bounds);
        let (cancel, confirm) = self.button_rects(panel);
        if confirm.contains(point)
        {
            Some(1)
        }
        else if cancel.contains(point)
        {
            Some(0)
        }
        else
        {
            None
        }
    }

    fn state(&self, index: usize) -> InteractionState
    {
        InteractionState::resolve(
            false,
            self.pressed == Some(index),
            self.hovered == Some(index),
        )
    }

    fn confirm_action(&mut self)
    {
        if let Some(callback) = &mut self.on_confirm
        {
            callback();
        }
    }

    fn cancel_action(&mut self)
    {
        if let Some(callback) = &mut self.on_cancel
        {
            callback();
        }
    }
}

impl Widget for Dialog
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let width = if constraints.has_bounded_width()
        {
            constraints.max.width
        }
        else
        {
            self.width
        };
        let height = if constraints.has_bounded_height()
        {
            constraints.max.height
        }
        else
        {
            self.height
        };
        let key = (
            hash_text(&self.title)
                ^ hash_text(&self.message).rotate_left(1)
                ^ hash_text(&self.confirm_label).rotate_left(2)
                ^ hash_text(&self.cancel_label).rotate_left(3),
            self.font_size.to_bits(),
            self.scale.to_bits(),
        );
        if self.cached_key != Some(key)
        {
            let mut system = global().lock().expect("text system poisoned");
            let text_width = (self.width - 40.0).max(1.0);
            self.title_layout = Some(system.layout(
                &self.title,
                self.font_size * 1.3,
                Some(text_width),
                self.scale.max(0.1),
            ));
            self.message_layout = Some(system.layout(
                &self.message,
                self.font_size,
                Some(text_width),
                self.scale.max(0.1),
            ));
            self.confirm_layout = Some(system.layout(
                &self.confirm_label,
                self.font_size,
                None,
                self.scale.max(0.1),
            ));
            self.cancel_layout = Some(system.layout(
                &self.cancel_label,
                self.font_size,
                None,
                self.scale.max(0.1),
            ));
            self.cached_key = Some(key);
        }
        constraints.constrain(Size::new(width, height))
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        self.bounds = rect;
        Vec::new()
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        let panel = self.panel_rect(rect);
        self.skin.paint_panel(panel, ctx);

        ctx.push_clip(panel.inset(EdgeInsets::all(20.0)));
        if let Some(layout) = &self.title_layout
        {
            draw_layout(
                layout,
                Point::new(panel.min.x + 20.0, panel.min.y + 18.0),
                self.skin.title_color(),
                ctx,
            );
        }
        if let Some(layout) = &self.message_layout
        {
            draw_layout(
                layout,
                Point::new(panel.min.x + 20.0, panel.min.y + 56.0),
                self.skin.message_color(),
                ctx,
            );
        }
        ctx.pop_clip();

        let (cancel, confirm) = self.button_rects(panel);
        self.skin
            .paint_button(cancel, self.state(0), false, ctx);
        self.skin
            .paint_button(confirm, self.state(1), true, ctx);
        if let Some(layout) = &self.cancel_layout
        {
            draw_centered(
                layout,
                cancel,
                self.skin.button_text_color(false),
                ctx,
            );
        }
        if let Some(layout) = &self.confirm_layout
        {
            draw_centered(
                layout,
                confirm,
                self.skin.button_text_color(true),
                ctx,
            );
        }
    }

    fn event(&mut self, event: &UiEvent, ctx: &mut EventCtx<'_>) -> EventResponse
    {
        match event
        {
            UiEvent::MouseMove { .. } => {
                let hovered = self.button_at(ctx.pointer);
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
            UiEvent::MouseDown {
                button: MouseButton::Left,
                ..
            } => {
                self.pressed = self.button_at(ctx.pointer);
                if !self.panel_rect(self.bounds).contains(ctx.pointer)
                {
                    ctx.close_popup = true;
                }
                EventResponse::CONSUMED.paint()
            }
            UiEvent::MouseUp { .. } => {
                let pressed = self.pressed;
                self.pressed = None;
                if let Some(index) = pressed
                {
                    if self.button_at(ctx.pointer) == Some(index)
                    {
                        if index == 1
                        {
                            self.confirm_action();
                        }
                        else
                        {
                            self.cancel_action();
                        }
                        ctx.close_popup = true;
                    }
                }
                EventResponse::CONSUMED.paint()
            }
            UiEvent::KeyDown { key, .. } => match key
            {
                Key::Enter => {
                    self.confirm_action();
                    ctx.close_popup = true;
                    EventResponse::CONSUMED.paint()
                }
                Key::Escape => {
                    self.cancel_action();
                    ctx.close_popup = true;
                    EventResponse::CONSUMED.paint()
                }
                _ => EventResponse::NONE,
            },
            _ => EventResponse::NONE,
        }
    }
}

fn draw_layout(
    layout: &TextLayout,
    offset: Point,
    color: Color,
    ctx: &mut PaintCtx<'_>,
)
{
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

fn draw_centered(layout: &TextLayout, rect: Rect, color: Color, ctx: &mut PaintCtx<'_>)
{
    let offset = Point::new(
        rect.center().x - layout.size.width * 0.5,
        rect.center().y - layout.size.height * 0.5,
    );
    draw_layout(layout, offset, color, ctx);
}

#[cfg(test)]
mod tests
{
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn confirm_button_fires()
    {
        let confirmed = Rc::new(Cell::new(0));
        let counter = confirmed.clone();
        let mut dialog = Dialog::new(PrimitiveDialogSkin::basic(), "Title", "Message")
            .confirm("OK", move || counter.set(counter.get() + 1));
        dialog.arrange(Rect::from_xywh(0.0, 0.0, 800.0, 600.0), &[]);
        let panel = dialog.panel_rect(dialog.bounds);
        let (_, confirm) = dialog.button_rects(panel);
        let point = confirm.center();
        let mut id_tree = vexa_core::UiTree::new();
        let id = id_tree.add(vexa_core::Solid::new(Color::WHITE).size(1.0, 1.0));
        let mut focus = None;
        let mut capture = None;
        let mut popup = None;
        let mut ctx = EventCtx {
            id,
            focus: &mut focus,
            capture: &mut capture,
            modifiers: vexa_core::Modifiers::default(),
            pointer: point,
            focused: false,
            popup_anchor: None,
            popup: &mut popup,
            close_popup: false,
            request_layout: false,
            request_paint: false,
            now: 0.0,
        };
        dialog.event(
            &UiEvent::MouseDown {
                pos: point,
                button: MouseButton::Left,
            },
            &mut ctx,
        );
        dialog.event(
            &UiEvent::MouseUp {
                pos: point,
                button: MouseButton::Left,
            },
            &mut ctx,
        );
        assert_eq!(confirmed.get(), 1);
        assert!(ctx.close_popup);
    }
}