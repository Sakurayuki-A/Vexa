use std::cell::RefCell;
use std::rc::Rc;

use vexa_core::{
    BoxStyle, Color, Constraints, PaintCtx, Point, Rect, Size, Widget,
};

use crate::{global, TextLayout};

const TOAST_HEIGHT: f32 = 44.0;
const TOAST_GAP: f32 = 8.0;
const MAX_TOASTS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind
{
    Info,
    Success,
    Error,
}

pub trait ToastSkin: 'static
{
    fn paint(&self, rect: Rect, kind: ToastKind, ctx: &mut PaintCtx<'_>);

    fn text_color(&self) -> Color;

    fn accent(&self, kind: ToastKind) -> Color;
}

pub struct PrimitiveToastSkin
{
    pub fill: Color,
    pub border: Color,
    pub text: Color,
    pub info: Color,
    pub success: Color,
    pub error: Color,
    pub border_width: f32,
}

impl PrimitiveToastSkin
{
    pub fn basic() -> Self
    {
        Self {
            fill: Color::WHITE,
            border: Color::hex_rgb(0xCCCCCC),
            text: Color::BLACK,
            info: Color::hex_rgb(0x222222),
            success: Color::hex_rgb(0x37D67A),
            error: Color::hex_rgb(0xE5484D),
            border_width: 1.0,
        }
    }
}

impl ToastSkin for PrimitiveToastSkin
{
    fn paint(&self, rect: Rect, _kind: ToastKind, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(
            rect,
            BoxStyle::fill(self.fill).border(self.border_width, self.border),
        );
    }

    fn text_color(&self) -> Color
    {
        self.text
    }

    fn accent(&self, kind: ToastKind) -> Color
    {
        match kind
        {
            ToastKind::Info => self.info,
            ToastKind::Success => self.success,
            ToastKind::Error => self.error,
        }
    }
}

struct ToastRequest
{
    text: String,
    kind: ToastKind,
    duration: f32,
}

struct ActiveToast
{
    text: String,
    kind: ToastKind,
    remaining: f32,
    layout: Option<TextLayout>,
}

#[derive(Clone)]
pub struct ToastQueue
{
    pending: Rc<RefCell<Vec<ToastRequest>>>,
}

impl ToastQueue
{
    pub fn new() -> Self
    {
        Self {
            pending: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn push(&self, text: impl Into<String>, kind: ToastKind)
    {
        self.pending.borrow_mut().push(ToastRequest {
            text: text.into(),
            kind,
            duration: 3.2,
        });
    }

    pub fn host(&self, skin: impl ToastSkin) -> ToastHost
    {
        ToastHost::new(skin, self.clone())
    }
}

impl Default for ToastQueue
{
    fn default() -> Self
    {
        Self::new()
    }
}

pub struct ToastHost
{
    pub skin: Box<dyn ToastSkin>,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub scale: f32,
    pending: Rc<RefCell<Vec<ToastRequest>>>,
    active: Vec<ActiveToast>,
}

impl ToastHost
{
    pub fn new(skin: impl ToastSkin, queue: ToastQueue) -> Self
    {
        Self {
            skin: Box::new(skin),
            width: 340.0,
            height: 200.0,
            font_size: 13.0,
            scale: 1.0,
            pending: queue.pending,
            active: Vec::new(),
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
}

impl Widget for ToastHost
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::new(self.width, self.height))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.push_clip(rect);
        let mut y = rect.min.y;
        for toast in self.active.iter().take(MAX_TOASTS)
        {
            let toast_rect = Rect::from_xywh(rect.min.x, y, rect.width(), TOAST_HEIGHT);
            self.skin.paint(toast_rect, toast.kind, ctx);
            ctx.rect(
                Rect::from_xywh(toast_rect.min.x, toast_rect.min.y, 4.0, toast_rect.height()),
                BoxStyle::fill(self.skin.accent(toast.kind)),
            );
            if let Some(layout) = &toast.layout
            {
                let offset = Point::new(
                    toast_rect.min.x + 14.0,
                    toast_rect.min.y + (toast_rect.height() - layout.size.height) * 0.5,
                );
                let color = self.skin.text_color();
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
            y += TOAST_HEIGHT + TOAST_GAP;
        }
        ctx.pop_clip();
    }

    fn tick(&mut self, dt: f32) -> bool
    {
        let requests: Vec<ToastRequest> = {
            let mut pending = self.pending.borrow_mut();
            pending.drain(..).collect()
        };
        let mut changed = !requests.is_empty();
        for request in requests
        {
            if self.active.len() >= MAX_TOASTS
            {
                self.active.remove(0);
            }
            self.active.push(ActiveToast {
                text: request.text,
                kind: request.kind,
                remaining: request.duration,
                layout: None,
            });
        }

        for toast in &mut self.active
        {
            toast.remaining -= dt;
        }
        let before = self.active.len();
        self.active.retain(|toast| toast.remaining > 0.0);
        if before != self.active.len()
        {
            changed = true;
        }

        let width = (self.width - 28.0).max(1.0);
        for toast in &mut self.active
        {
            if toast.layout.is_none()
            {
                toast.layout = Some(global().lock().expect("text system poisoned").layout(
                    &toast.text,
                    self.font_size,
                    Some(width),
                    self.scale.max(0.1),
                ));
            }
        }

        changed || !self.active.is_empty()
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn queue_delivers_and_expires()
    {
        let queue = ToastQueue::new();
        let mut host = queue.host(PrimitiveToastSkin::basic());
        queue.push("Hello", ToastKind::Info);
        assert!(host.tick(0.016));
        assert_eq!(host.active.len(), 1);
        assert!(host.tick(4.0));
        assert_eq!(host.active.len(), 0);
        assert!(!host.tick(0.016));
    }
}