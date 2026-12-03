use crate::event::{EventResponse, Modifiers, UiEvent};
use crate::geometry::{Constraints, EdgeInsets, Point, Rect, Size};
use crate::paint::{BoxStyle, ImageTiling, PaintCtx, TextureId, Transform2D};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WidgetId(pub(crate) u32);

impl WidgetId
{
    pub const fn index(self) -> usize
    {
        self.0 as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutPass
{
    First,
    Second,
}

pub struct PopupRequest
{
    pub anchor: WidgetId,
    pub content: Box<dyn Widget>,
    pub size: Size,
    pub offset: Point,
    pub modal: bool,
}

pub struct EventCtx<'a>
{
    pub id: WidgetId,
    pub focus: &'a mut Option<WidgetId>,
    pub capture: &'a mut Option<WidgetId>,
    pub modifiers: Modifiers,
    pub pointer: Point,
    pub focused: bool,
    pub popup_anchor: Option<WidgetId>,
    pub popup: &'a mut Option<PopupRequest>,
    pub close_popup: bool,
    pub request_layout: bool,
    pub request_paint: bool,
    pub now: f64,
}

impl<'a> EventCtx<'a>
{
    pub fn request_focus(&mut self)
    {
        *self.focus = Some(self.id);
    }

    pub fn capture_pointer(&mut self)
    {
        *self.capture = Some(self.id);
    }

    pub fn release_pointer(&mut self)
    {
        if *self.capture == Some(self.id)
        {
            *self.capture = None;
        }
    }

    pub fn invalidate_paint(&mut self)
    {
        self.request_paint = true;
    }

    pub fn invalidate_layout(&mut self)
    {
        self.request_layout = true;
        self.request_paint = true;
    }

    pub fn open_popup(&mut self, content: impl Widget, size: Size, offset: Point)
    {
        *self.popup = Some(PopupRequest {
            anchor: self.id,
            content: Box::new(content),
            size,
            offset,
            modal: false,
        });
    }

    pub fn open_modal(&mut self, content: impl Widget)
    {
        *self.popup = Some(PopupRequest {
            anchor: self.id,
            content: Box::new(content),
            size: Size::ZERO,
            offset: Point::ZERO,
            modal: true,
        });
    }

    pub fn result(&self) -> EventResponse
    {
        EventResponse {
            consumed: false,
            request_layout: self.request_layout,
            request_paint: self.request_paint,
        }
    }
}

pub trait Widget: 'static
{
    fn flex(&self) -> f32
    {
        0.0
    }

    fn child_constraints(
        &self,
        constraints: Constraints,
        _index: usize,
        _pass: LayoutPass,
        _sizes: &[Size],
        _flex: &[f32],
    ) -> Constraints
    {
        constraints
    }

    fn needs_second_pass(&self) -> bool
    {
        false
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size;

    fn arrange(&mut self, _rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        Vec::new()
    }

    fn paint(&self, _rect: Rect, _ctx: &mut PaintCtx<'_>)
    {
    }

    fn event(&mut self, _event: &UiEvent, _ctx: &mut EventCtx<'_>) -> EventResponse
    {
        EventResponse::NONE
    }

    fn focusable(&self) -> bool
    {
        false
    }

    fn clips_children(&self) -> bool
    {
        false
    }

    fn visible(&self) -> bool
    {
        true
    }

    fn hit_test(&self, rect: Rect, point: Point) -> bool
    {
        rect.contains(point)
    }

    fn paint_overlay(&self, _rect: Rect, _ctx: &mut PaintCtx<'_>)
    {
    }

    fn poll(&mut self) -> bool
    {
        false
    }

    fn tick(&mut self, _dt: f32) -> bool
    {
        false
    }

    fn tick_popup(&mut self, _dt: f32, _id: WidgetId) -> Option<PopupRequest>
    {
        None
    }
}

pub struct Panel
{
    pub style: BoxStyle,
    pub padding: crate::geometry::EdgeInsets,
}

impl Panel
{
    pub fn new(style: BoxStyle) -> Self
    {
        Self {
            style,
            padding: crate::geometry::EdgeInsets::ZERO,
        }
    }

    pub fn fill(color: crate::color::Color) -> Self
    {
        Self::new(BoxStyle::fill(color))
    }

    pub fn padding(mut self, padding: crate::geometry::EdgeInsets) -> Self
    {
        self.padding = padding;
        self
    }
}

impl Widget for Panel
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
        constraints.deflate(self.padding)
    }

    fn measure(&mut self, constraints: Constraints, child_sizes: &[Size]) -> Size
    {
        let inner = child_sizes
            .iter()
            .copied()
            .fold(Size::ZERO, |acc, size| acc.max(size));
        let size = Size::new(
            inner.width + self.padding.horizontal(),
            inner.height + self.padding.vertical(),
        );
        constraints.constrain(size)
    }

    fn arrange(&mut self, rect: Rect, _child_sizes: &[Size]) -> Vec<Rect>
    {
        vec![rect.inset(self.padding)]
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(rect, self.style);
    }
}

pub struct Solid
{
    pub color: crate::color::Color,
    pub radius: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl Solid
{
    pub fn new(color: crate::color::Color) -> Self
    {
        Self {
            color,
            radius: 0.0,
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

    pub fn radius(mut self, radius: f32) -> Self
    {
        self.radius = radius;
        self
    }
}

impl Widget for Solid
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let size = Size::new(
            self.width.unwrap_or(constraints.min.width),
            self.height.unwrap_or(constraints.min.height),
        );
        constraints.constrain(size)
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.rect(
            rect,
            BoxStyle {
                fill: self.color,
                radius: self.radius,
                border_width: 0.0,
                border_color: crate::color::Color::TRANSPARENT,
            },
        );
    }
}

pub struct Image
{
    pub texture: TextureId,
    pub tint: crate::color::Color,
    pub radius: f32,
    pub corner_smoothing: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub source_size: Option<Size>,
    pub uv: Rect,
    pub margin: EdgeInsets,
    pub tiling: ImageTiling,
    pub transform: Transform2D,
}

impl Image
{
    pub fn new(texture: TextureId) -> Self
    {
        Self {
            texture,
            tint: crate::color::Color::WHITE,
            radius: 0.0,
            corner_smoothing: 0.0,
            width: None,
            height: None,
            source_size: None,
            uv: Rect::from_xywh(0.0, 0.0, 1.0, 1.0),
            margin: EdgeInsets::ZERO,
            tiling: ImageTiling::NoTile,
            transform: Transform2D::IDENTITY,
        }
    }

    pub fn tint(mut self, tint: crate::color::Color) -> Self
    {
        self.tint = tint;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self
    {
        self.radius = radius;
        self
    }

    pub fn corner_smoothing(mut self, smoothing: f32) -> Self
    {
        self.corner_smoothing = smoothing.clamp(0.0, 1.0);
        self
    }

    pub fn tiling(mut self, tiling: ImageTiling) -> Self
    {
        self.tiling = tiling;
        self
    }

    pub fn transform(mut self, transform: Transform2D) -> Self
    {
        self.transform = transform;
        self
    }

    pub fn width(mut self, width: f32) -> Self
    {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self
    {
        self.height = Some(height);
        self
    }

    pub fn source_size(mut self, size: Size) -> Self
    {
        self.source_size = Some(size);
        self
    }

    pub fn uv(mut self, uv: Rect) -> Self
    {
        self.uv = uv;
        self
    }

    pub fn margin(mut self, margin: EdgeInsets) -> Self
    {
        self.margin = margin;
        self
    }

    fn is_sliced(&self) -> bool
    {
        self.source_size.is_some()
            && (self.margin.left > 0.0
                || self.margin.top > 0.0
                || self.margin.right > 0.0
                || self.margin.bottom > 0.0)
    }

    fn slice_quads(&self, rect: Rect) -> Vec<(Rect, Rect)>
    {
        if !self.is_sliced()
        {
            return vec![(rect, self.uv)];
        }
        let source = self.source_size.unwrap_or(Size::ZERO);
        if source.width <= 0.0 || source.height <= 0.0 || rect.is_empty()
        {
            return vec![(rect, self.uv)];
        }

        let mut left = self.margin.left.max(0.0).min(source.width);
        let mut right = self.margin.right.max(0.0).min(source.width);
        let mut top = self.margin.top.max(0.0).min(source.height);
        let mut bottom = self.margin.bottom.max(0.0).min(source.height);

        let horizontal = left + right;
        if horizontal > rect.width() && horizontal > 0.0
        {
            let scale = rect.width() / horizontal;
            left *= scale;
            right *= scale;
        }
        let vertical = top + bottom;
        if vertical > rect.height() && vertical > 0.0
        {
            let scale = rect.height() / vertical;
            top *= scale;
            bottom *= scale;
        }

        let x = [
            rect.min.x,
            rect.min.x + left,
            rect.max.x - right,
            rect.max.x,
        ];
        let y = [
            rect.min.y,
            rect.min.y + top,
            rect.max.y - bottom,
            rect.max.y,
        ];
        let u = [
            self.uv.min.x,
            self.uv.min.x + self.uv.width() * (left / source.width),
            self.uv.max.x - self.uv.width() * (right / source.width),
            self.uv.max.x,
        ];
        let v = [
            self.uv.min.y,
            self.uv.min.y + self.uv.height() * (top / source.height),
            self.uv.max.y - self.uv.height() * (bottom / source.height),
            self.uv.max.y,
        ];

        let mut quads = Vec::with_capacity(9);
        for row in 0..3
        {
            for column in 0..3
            {
                let dst_width = x[column + 1] - x[column];
                let dst_height = y[row + 1] - y[row];
                if dst_width <= 0.0 || dst_height <= 0.0
                {
                    continue;
                }
                let src_width = u[column + 1] - u[column];
                let src_height = v[row + 1] - v[row];
                if src_width <= 0.0 || src_height <= 0.0
                {
                    continue;
                }
                quads.push((
                    Rect::from_xywh(x[column], y[row], dst_width, dst_height),
                    Rect::from_xywh(u[column], v[row], src_width, src_height),
                ));
            }
        }
        quads
    }
}

impl Widget for Image
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        let intrinsic = self.source_size.unwrap_or(Size::ZERO);
        let fallback_width = if intrinsic.width > 0.0
        {
            intrinsic.width
        }
        else
        {
            constraints.max.width
        };
        let fallback_height = if intrinsic.height > 0.0
        {
            intrinsic.height
        }
        else
        {
            constraints.max.height
        };
        let size = Size::new(
            self.width.unwrap_or(fallback_width),
            self.height.unwrap_or(fallback_height),
        );
        constraints.constrain(size)
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        if self.transform != Transform2D::IDENTITY
        {
            ctx.push_transform(Transform2D::around(rect.center(), self.transform));
        }
        let (radius, smoothing) = if self.is_sliced()
        {
            (0.0, 0.0)
        }
        else
        {
            (self.radius, self.corner_smoothing)
        };
        let tiling = if self.is_sliced()
        {
            ImageTiling::NoTile
        }
        else
        {
            self.tiling
        };
        let tiled_uv = if tiling != ImageTiling::NoTile
        {
            match self.source_size
            {
                Some(source) if source.width > 0.0 && source.height > 0.0 => {
                    let repeat_x = if tiling.horizontal()
                    {
                        rect.width() / source.width
                    }
                    else
                    {
                        1.0
                    };
                    let repeat_y = if tiling.vertical()
                    {
                        rect.height() / source.height
                    }
                    else
                    {
                        1.0
                    };
                    Some(Rect::from_xywh(
                        self.uv.min.x,
                        self.uv.min.y,
                        self.uv.width() * repeat_x,
                        self.uv.height() * repeat_y,
                    ))
                }
                _ => None,
            }
        }
        else
        {
            None
        };
        for (dst, src) in self.slice_quads(rect)
        {
            let src = tiled_uv.unwrap_or(src);
            ctx.image_tiled(dst, src, self.texture, self.tint, radius, smoothing, tiling);
        }
        if self.transform != Transform2D::IDENTITY
        {
            ctx.pop_transform();
        }
    }
}

pub struct BackgroundBlur
{
    pub strength: f32,
    pub corner_radius: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl BackgroundBlur
{
    pub fn new(strength: f32) -> Self
    {
        Self {
            strength: strength.max(0.0),
            corner_radius: 0.0,
            width: None,
            height: None,
        }
    }

    pub fn corner_radius(mut self, radius: f32) -> Self
    {
        self.corner_radius = radius.max(0.0);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self
    {
        self.width = Some(width);
        self.height = Some(height);
        self
    }
}

impl Widget for BackgroundBlur
{
    fn measure(&mut self, constraints: Constraints, _child_sizes: &[Size]) -> Size
    {
        constraints.constrain(Size::new(
            self.width.unwrap_or(constraints.max.width),
            self.height.unwrap_or(constraints.max.height),
        ))
    }

    fn paint(&self, rect: Rect, ctx: &mut PaintCtx<'_>)
    {
        ctx.background_blur(rect, self.strength, self.corner_radius);
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn plain_image_emits_single_quad()
    {
        let image = Image::new(TextureId::new(100));
        let rect = Rect::from_xywh(10.0, 20.0, 100.0, 50.0);
        let quads = image.slice_quads(rect);

        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].0, rect);
        assert_eq!(quads[0].1, Rect::from_xywh(0.0, 0.0, 1.0, 1.0));
    }

    #[test]
    fn nine_slice_produces_nine_quads()
    {
        let image = Image::new(TextureId::new(100))
            .source_size(Size::new(64.0, 64.0))
            .margin(EdgeInsets::all(8.0));
        let rect = Rect::from_xywh(0.0, 0.0, 128.0, 128.0);
        let quads = image.slice_quads(rect);

        assert_eq!(quads.len(), 9);
        assert_eq!(quads[0].0, Rect::from_xywh(0.0, 0.0, 8.0, 8.0));
        assert_eq!(quads[0].1, Rect::from_xywh(0.0, 0.0, 0.125, 0.125));
        assert_eq!(quads[8].0, Rect::from_xywh(120.0, 120.0, 8.0, 8.0));
    }

    #[test]
    fn nine_slice_clamps_to_small_target()
    {
        let image = Image::new(TextureId::new(100))
            .source_size(Size::new(64.0, 64.0))
            .margin(EdgeInsets::all(8.0));
        let rect = Rect::from_xywh(0.0, 0.0, 10.0, 10.0);

        for (dst, _) in image.slice_quads(rect)
        {
            assert!(dst.width() > 0.0 && dst.height() > 0.0);
            assert!(dst.min.x >= 0.0 && dst.max.x <= 10.0);
            assert!(dst.min.y >= 0.0 && dst.max.y <= 10.0);
        }
    }
}