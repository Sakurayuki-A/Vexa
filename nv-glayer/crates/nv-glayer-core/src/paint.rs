use crate::color::Color;
use crate::geometry::{Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);

impl TextureId
{
    pub const WHITE: Self = Self(0);
    pub const GLYPH_ATLAS: Self = Self(1);
    pub const ICON_ATLAS: Self = Self(2);

    pub const fn new(id: u32) -> Self
    {
        Self(id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChevronDirection
{
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxStyle
{
    pub fill: Color,
    pub radius: f32,
    pub border_width: f32,
    pub border_color: Color,
}

impl BoxStyle
{
    pub fn fill(color: Color) -> Self
    {
        Self {
            fill: color,
            radius: 0.0,
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
        }
    }

    pub fn rounded(color: Color, radius: f32) -> Self
    {
        Self {
            fill: color,
            radius,
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
        }
    }

    pub fn border(mut self, width: f32, color: Color) -> Self
    {
        self.border_width = width;
        self.border_color = color;
        self
    }
}

impl Default for BoxStyle
{
    fn default() -> Self
    {
        Self::fill(Color::TRANSPARENT)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageTiling
{
    #[default]
    NoTile,
    Horizontal,
    Vertical,
    Both,
}

impl ImageTiling
{
    pub fn horizontal(self) -> bool
    {
        matches!(self, Self::Horizontal | Self::Both)
    }

    pub fn vertical(self) -> bool
    {
        matches!(self, Self::Vertical | Self::Both)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform2D
{
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}

impl Transform2D
{
    pub const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };

    pub fn translate(x: f32, y: f32) -> Self
    {
        Self {
            tx: x,
            ty: y,
            ..Self::IDENTITY
        }
    }

    pub fn scale(sx: f32, sy: f32) -> Self
    {
        Self {
            a: sx,
            d: sy,
            ..Self::IDENTITY
        }
    }

    pub fn rotate(radians: f32) -> Self
    {
        let (sin, cos) = radians.sin_cos();
        Self {
            a: cos,
            b: sin,
            c: -sin,
            d: cos,
            tx: 0.0,
            ty: 0.0,
        }
    }

    pub fn shear(sx: f32, sy: f32) -> Self
    {
        Self {
            b: sy,
            c: sx,
            ..Self::IDENTITY
        }
    }

    pub fn around(center: Point, transform: Transform2D) -> Self
    {
        Self::translate(center.x, center.y)
            .concat(transform)
            .concat(Self::translate(-center.x, -center.y))
    }

    pub fn concat(self, other: Self) -> Self
    {
        Self {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            tx: self.a * other.tx + self.c * other.ty + self.tx,
            ty: self.b * other.tx + self.d * other.ty + self.ty,
        }
    }

    pub fn apply(self, point: Point) -> Point
    {
        Point::new(
            self.a * point.x + self.c * point.y + self.tx,
            self.b * point.x + self.d * point.y + self.ty,
        )
    }
}

impl Default for Transform2D
{
    fn default() -> Self
    {
        Self::IDENTITY
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshVertex
{
    pub position: Point,
    pub color: Color,
    pub uv: Point,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand
{
    PushClip(Rect),
    PopClip,
    PushTransform(Transform2D),
    PopTransform,
    BackgroundBlur {
        rect: Rect,
        strength: f32,
        corner_radius: f32,
    },
    Mesh {
        vertices: Vec<MeshVertex>,
        indices: Vec<u32>,
    },
    Rect { rect: Rect, style: BoxStyle },
    Gradient {
        rect: Rect,
        start: Color,
        end: Color,
        angle: f32,
        radius: f32,
    },
    Line {
        from: Point,
        to: Point,
        thickness: f32,
        color: Color,
    },
    Image {
        rect: Rect,
        uv: Rect,
        texture: TextureId,
        tint: Color,
        radius: f32,
        smoothing: f32,
        tiling: ImageTiling,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlurRequest
{
    pub rect: Rect,
    pub strength: f32,
    pub corner_radius: f32,
}

#[derive(Clone, Debug)]
pub struct LayeredPaint
{
    pub base: DrawList,
    pub blur: Option<BlurRequest>,
    pub overlay: DrawList,
}

#[derive(Clone, Debug)]
pub struct DrawList
{
    commands: Vec<DrawCommand>,
    clip_stack: Vec<Rect>,
    transform_stack: Vec<Transform2D>,
}

impl DrawList
{
    pub fn new() -> Self
    {
        Self {
            commands: Vec::new(),
            clip_stack: vec![Rect::from_xywh(0.0, 0.0, f32::MAX, f32::MAX)],
            transform_stack: vec![Transform2D::IDENTITY],
        }
    }

    pub fn clear(&mut self)
    {
        self.commands.clear();
        self.clip_stack.clear();
        self.clip_stack
            .push(Rect::from_xywh(0.0, 0.0, f32::MAX, f32::MAX));
        self.transform_stack.clear();
        self.transform_stack.push(Transform2D::IDENTITY);
    }

    pub fn commands(&self) -> &[DrawCommand]
    {
        &self.commands
    }

    pub fn append(&mut self, other: &DrawList)
    {
        self.commands.extend(other.commands.iter().cloned());
    }

    pub fn from_commands(commands: Vec<DrawCommand>) -> Self
    {
        Self {
            commands,
            clip_stack: vec![Rect::from_xywh(0.0, 0.0, f32::MAX, f32::MAX)],
            transform_stack: vec![Transform2D::IDENTITY],
        }
    }

    pub fn background_blur(&mut self, rect: Rect, strength: f32, corner_radius: f32)
    {
        if rect.is_empty() || strength <= 0.0
        {
            return;
        }
        self.commands.push(DrawCommand::BackgroundBlur {
            rect,
            strength,
            corner_radius,
        });
    }

    pub fn current_clip(&self) -> Rect
    {
        *self.clip_stack.last().unwrap()
    }

    pub fn push_clip(&mut self, rect: Rect) -> Rect
    {
        let clip = self.current_clip().intersect(rect);
        self.clip_stack.push(clip);
        self.commands.push(DrawCommand::PushClip(clip));
        clip
    }

    pub fn pop_clip(&mut self)
    {
        if self.clip_stack.len() > 1
        {
            self.clip_stack.pop();
            self.commands.push(DrawCommand::PopClip);
        }
    }

    pub fn push_transform(&mut self, transform: Transform2D)
    {
        let current = *self.transform_stack.last().unwrap_or(&Transform2D::IDENTITY);
        let combined = current.concat(transform);
        self.transform_stack.push(combined);
        self.commands.push(DrawCommand::PushTransform(combined));
    }

    pub fn pop_transform(&mut self)
    {
        if self.transform_stack.len() > 1
        {
            self.transform_stack.pop();
            self.commands.push(DrawCommand::PopTransform);
        }
    }

    pub fn current_transform(&self) -> Transform2D
    {
        *self.transform_stack.last().unwrap_or(&Transform2D::IDENTITY)
    }

    pub fn rect(&mut self, rect: Rect, style: BoxStyle)
    {
        if rect.is_empty() || style.fill.a <= 0.0 && style.border_width <= 0.0
        {
            return;
        }
        self.commands.push(DrawCommand::Rect { rect, style });
    }

    pub fn gradient(&mut self, rect: Rect, start: Color, end: Color, angle: f32, radius: f32)
    {
        if rect.is_empty() || start.a <= 0.0 && end.a <= 0.0
        {
            return;
        }
        self.commands.push(DrawCommand::Gradient {
            rect,
            start,
            end,
            angle,
            radius,
        });
    }

    pub fn image(&mut self, rect: Rect, uv: Rect, texture: TextureId, tint: Color, radius: f32)
    {
        self.image_smooth(rect, uv, texture, tint, radius, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn image_smooth(
        &mut self,
        rect: Rect,
        uv: Rect,
        texture: TextureId,
        tint: Color,
        radius: f32,
        smoothing: f32,
    )
    {
        if rect.is_empty()
        {
            return;
        }
        self.commands.push(DrawCommand::Image {
            rect,
            uv,
            texture,
            tint,
            radius,
            smoothing,
            tiling: ImageTiling::NoTile,
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn image_tiled(
        &mut self,
        rect: Rect,
        uv: Rect,
        texture: TextureId,
        tint: Color,
        radius: f32,
        smoothing: f32,
        tiling: ImageTiling,
    )
    {
        if rect.is_empty()
        {
            return;
        }
        self.commands.push(DrawCommand::Image {
            rect,
            uv,
            texture,
            tint,
            radius,
            smoothing,
            tiling,
        });
    }

    pub fn line(&mut self, from: Point, to: Point, thickness: f32, color: Color)
    {
        if color.a <= 0.0 || thickness <= 0.0 || from == to
        {
            return;
        }
        self.commands.push(DrawCommand::Line {
            from,
            to,
            thickness,
            color,
        });
    }

    pub fn mesh(&mut self, vertices: Vec<MeshVertex>, indices: Vec<u32>)
    {
        if vertices.is_empty() || indices.is_empty()
        {
            return;
        }
        self.commands.push(DrawCommand::Mesh { vertices, indices });
    }
}

impl Default for DrawList
{
    fn default() -> Self
    {
        Self::new()
    }
}

pub struct PaintCtx<'a>
{
    pub list: &'a mut DrawList,
    pub opacity: f32,
}

impl<'a> PaintCtx<'a>
{
    pub fn new(list: &'a mut DrawList) -> Self
    {
        Self { list, opacity: 1.0 }
    }

    pub fn push_clip(&mut self, rect: Rect)
    {
        self.list.push_clip(rect);
    }

    pub fn pop_clip(&mut self)
    {
        self.list.pop_clip();
    }

    pub fn push_transform(&mut self, transform: Transform2D)
    {
        self.list.push_transform(transform);
    }

    pub fn pop_transform(&mut self)
    {
        self.list.pop_transform();
    }

    pub fn background_blur(&mut self, rect: Rect, strength: f32, corner_radius: f32)
    {
        self.list.background_blur(rect, strength, corner_radius);
    }

    pub fn rect(&mut self, rect: Rect, style: BoxStyle)
    {
        let mut style = style;
        style.fill = style.fill.scale_alpha(self.opacity);
        style.border_color = style.border_color.scale_alpha(self.opacity);
        self.list.rect(rect, style);
    }

    pub fn gradient(&mut self, rect: Rect, start: Color, end: Color, angle: f32, radius: f32)
    {
        self.list.gradient(
            rect,
            start.scale_alpha(self.opacity),
            end.scale_alpha(self.opacity),
            angle,
            radius,
        );
    }

    pub fn image(&mut self, rect: Rect, uv: Rect, texture: TextureId, tint: Color, radius: f32)
    {
        self.image_smooth(rect, uv, texture, tint, radius, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn image_smooth(
        &mut self,
        rect: Rect,
        uv: Rect,
        texture: TextureId,
        tint: Color,
        radius: f32,
        smoothing: f32,
    )
    {
        self.list.image_smooth(
            rect,
            uv,
            texture,
            tint.scale_alpha(self.opacity),
            radius,
            smoothing,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn image_tiled(
        &mut self,
        rect: Rect,
        uv: Rect,
        texture: TextureId,
        tint: Color,
        radius: f32,
        smoothing: f32,
        tiling: ImageTiling,
    )
    {
        self.list.image_tiled(
            rect,
            uv,
            texture,
            tint.scale_alpha(self.opacity),
            radius,
            smoothing,
            tiling,
        );
    }

    pub fn line(&mut self, from: Point, to: Point, thickness: f32, color: Color)
    {
        self.list
            .line(from, to, thickness, color.scale_alpha(self.opacity));
    }

    pub fn mesh(&mut self, vertices: Vec<MeshVertex>, indices: Vec<u32>)
    {
        let vertices = vertices
            .into_iter()
            .map(|vertex| MeshVertex {
                color: vertex.color.scale_alpha(self.opacity),
                ..vertex
            })
            .collect();
        self.list.mesh(vertices, indices);
    }

    pub fn chevron(
        &mut self,
        center: Point,
        direction: ChevronDirection,
        half_width: f32,
        half_height: f32,
        thickness: f32,
        color: Color,
    )
    {
        let (start, apex, end) = match direction
        {
            ChevronDirection::Up => (
                Point::new(center.x - half_width, center.y + half_height),
                Point::new(center.x, center.y - half_height),
                Point::new(center.x + half_width, center.y + half_height),
            ),
            ChevronDirection::Down => (
                Point::new(center.x - half_width, center.y - half_height),
                Point::new(center.x, center.y + half_height),
                Point::new(center.x + half_width, center.y - half_height),
            ),
            ChevronDirection::Left => (
                Point::new(center.x + half_height, center.y - half_width),
                Point::new(center.x - half_height, center.y),
                Point::new(center.x + half_height, center.y + half_width),
            ),
            ChevronDirection::Right => (
                Point::new(center.x - half_height, center.y - half_width),
                Point::new(center.x + half_height, center.y),
                Point::new(center.x - half_height, center.y + half_width),
            ),
        };
        self.line(start, apex, thickness, color);
        self.line(apex, end, thickness, color);
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use crate::color::Color;

    #[test]
    fn clip_is_intersected()
    {
        let mut list = DrawList::new();
        list.push_clip(Rect::from_xywh(0.0, 0.0, 100.0, 100.0));
        list.push_clip(Rect::from_xywh(50.0, 50.0, 100.0, 100.0));
        assert_eq!(list.current_clip().min.x, 50.0);
        assert_eq!(list.current_clip().max.x, 100.0);
        list.pop_clip();
        assert_eq!(list.current_clip().min.x, 0.0);
    }

    #[test]
    fn balanced_pop_is_safe()
    {
        let mut list = DrawList::new();
        list.pop_clip();
        list.pop_clip();
        assert_eq!(list.commands().len(), 0);
    }

    #[test]
    fn empty_rect_is_skipped()
    {
        let mut list = DrawList::new();
        list.rect(Rect::ZERO, BoxStyle::fill(Color::WHITE));
        assert!(list.commands().is_empty());
    }
}