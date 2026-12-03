use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point
{
    pub x: f32,
    pub y: f32,
}

impl Point
{
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self
    {
        Self { x, y }
    }

    pub const fn splat(value: f32) -> Self
    {
        Self { x: value, y: value }
    }

    pub fn distance(self, other: Self) -> f32
    {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    pub fn min(self, other: Self) -> Self
    {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    pub fn max(self, other: Self) -> Self
    {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }

    pub fn is_finite(self) -> bool
    {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl Add for Point
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self
    {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Point
{
    fn add_assign(&mut self, rhs: Self)
    {
        *self = *self + rhs;
    }
}

impl Sub for Point
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self
    {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Point
{
    fn sub_assign(&mut self, rhs: Self)
    {
        *self = *self - rhs;
    }
}

impl Mul<f32> for Point
{
    type Output = Self;

    fn mul(self, rhs: f32) -> Self
    {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Div<f32> for Point
{
    type Output = Self;

    fn div(self, rhs: f32) -> Self
    {
        Self::new(self.x / rhs, self.y / rhs)
    }
}

impl Neg for Point
{
    type Output = Self;

    fn neg(self) -> Self
    {
        Self::new(-self.x, -self.y)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size
{
    pub width: f32,
    pub height: f32,
}

impl Size
{
    pub const ZERO: Self = Self { width: 0.0, height: 0.0 };

    pub const fn new(width: f32, height: f32) -> Self
    {
        Self { width, height }
    }

    pub const fn splat(value: f32) -> Self
    {
        Self { width: value, height: value }
    }

    pub fn area(self) -> f32
    {
        self.width * self.height
    }

    pub fn min(self, other: Self) -> Self
    {
        Self::new(self.width.min(other.width), self.height.min(other.height))
    }

    pub fn max(self, other: Self) -> Self
    {
        Self::new(self.width.max(other.width), self.height.max(other.height))
    }

    pub fn is_empty(self) -> bool
    {
        self.width <= 0.0 || self.height <= 0.0
    }

    pub fn is_finite(self) -> bool
    {
        self.width.is_finite() && self.height.is_finite()
    }

    pub const fn to_point(self) -> Point
    {
        Point::new(self.width, self.height)
    }
}

impl Add for Size
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self
    {
        Self::new(self.width + rhs.width, self.height + rhs.height)
    }
}

impl Sub for Size
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self
    {
        Self::new(self.width - rhs.width, self.height - rhs.height)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect
{
    pub min: Point,
    pub max: Point,
}

impl Rect
{
    pub const ZERO: Self = Self { min: Point::ZERO, max: Point::ZERO };

    pub const fn from_min_max(min: Point, max: Point) -> Self
    {
        Self { min, max }
    }

    pub fn from_xywh(x: f32, y: f32, width: f32, height: f32) -> Self
    {
        Self::from_min_max(Point::new(x, y), Point::new(x + width, y + height))
    }

    pub const fn from_origin_size(origin: Point, size: Size) -> Self
    {
        Self {
            min: origin,
            max: Point::new(origin.x + size.width, origin.y + size.height),
        }
    }

    pub fn origin(self) -> Point
    {
        self.min
    }

    pub fn size(self) -> Size
    {
        Size::new(self.width(), self.height())
    }

    pub fn width(self) -> f32
    {
        self.max.x - self.min.x
    }

    pub fn height(self) -> f32
    {
        self.max.y - self.min.y
    }

    pub fn center(self) -> Point
    {
        Point::new(
            (self.min.x + self.max.x) * 0.5,
            (self.min.y + self.max.y) * 0.5,
        )
    }

    pub fn is_empty(self) -> bool
    {
        self.max.x <= self.min.x || self.max.y <= self.min.y
    }

    pub fn contains(self, point: Point) -> bool
    {
        point.x >= self.min.x
            && point.y >= self.min.y
            && point.x < self.max.x
            && point.y < self.max.y
    }

    pub fn intersects(self, other: Self) -> bool
    {
        !self.intersect(other).is_empty()
    }

    pub fn intersect(self, other: Self) -> Self
    {
        Self::from_min_max(self.min.max(other.min), self.max.min(other.max))
    }

    pub fn union(self, other: Self) -> Self
    {
        Self::from_min_max(self.min.min(other.min), self.max.max(other.max))
    }

    pub fn translate(self, offset: Point) -> Self
    {
        Self::from_min_max(self.min + offset, self.max + offset)
    }

    pub fn inset(self, edges: EdgeInsets) -> Self
    {
        Self::from_min_max(
            Point::new(self.min.x + edges.left, self.min.y + edges.top),
            Point::new(self.max.x - edges.right, self.max.y - edges.bottom),
        )
    }

    pub fn outset(self, edges: EdgeInsets) -> Self
    {
        self.inset(edges.neg())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeInsets
{
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl EdgeInsets
{
    pub const ZERO: Self = Self {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
    };

    pub const fn all(value: f32) -> Self
    {
        Self {
            left: value,
            top: value,
            right: value,
            bottom: value,
        }
    }

    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self
    {
        Self {
            left: horizontal,
            top: vertical,
            right: horizontal,
            bottom: vertical,
        }
    }

    pub const fn only(left: f32, top: f32, right: f32, bottom: f32) -> Self
    {
        Self { left, top, right, bottom }
    }

    pub fn horizontal(self) -> f32
    {
        self.left + self.right
    }

    pub fn vertical(self) -> f32
    {
        self.top + self.bottom
    }

    pub fn size(self) -> Size
    {
        Size::new(self.horizontal(), self.vertical())
    }

    pub const fn neg(self) -> Self
    {
        Self {
            left: -self.left,
            top: -self.top,
            right: -self.right,
            bottom: -self.bottom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Constraints
{
    pub min: Size,
    pub max: Size,
}

impl Constraints
{
    pub const fn new(min: Size, max: Size) -> Self
    {
        Self { min, max }
    }

    pub const fn loose(max: Size) -> Self
    {
        Self { min: Size::ZERO, max }
    }

    pub const fn tight(size: Size) -> Self
    {
        Self { min: size, max: size }
    }

    pub fn tight_width(self, width: f32) -> Self
    {
        Self::new(
            Size::new(width, self.min.height),
            Size::new(width, self.max.height),
        )
    }

    pub fn tight_height(self, height: f32) -> Self
    {
        Self::new(
            Size::new(self.min.width, height),
            Size::new(self.max.width, height),
        )
    }

    pub fn constrain(self, size: Size) -> Size
    {
        size.max(self.min).min(self.max)
    }

    pub fn deflate(self, edges: EdgeInsets) -> Self
    {
        let delta = edges.size();
        let min = Size::new(
            (self.min.width - delta.width).max(0.0),
            (self.min.height - delta.height).max(0.0),
        );
        let max = Size::new(
            (self.max.width - delta.width).max(0.0),
            (self.max.height - delta.height).max(0.0),
        );
        Self::new(min, max)
    }

    pub fn has_bounded_width(self) -> bool
    {
        self.max.width.is_finite()
    }

    pub fn has_bounded_height(self) -> bool
    {
        self.max.height.is_finite()
    }

    pub fn max_width(self) -> f32
    {
        self.max.width
    }

    pub fn max_height(self) -> f32
    {
        self.max.height
    }
}

impl Default for Constraints
{
    fn default() -> Self
    {
        Self {
            min: Size::ZERO,
            max: Size::new(f32::INFINITY, f32::INFINITY),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align
{
    #[default]
    Start,
    Center,
    End,
    Stretch,
}

impl Align
{
    pub fn offset(self, available: f32, size: f32) -> f32
    {
        match self
        {
            Self::Start | Self::Stretch => 0.0,
            Self::Center => (available - size) * 0.5,
            Self::End => available - size,
        }
    }

    pub fn size(self, available: f32, size: f32) -> f32
    {
        match self
        {
            Self::Stretch => available,
            _ => size,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis
{
    #[default]
    Horizontal,
    Vertical,
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn rect_contains_uses_half_open_bounds()
    {
        let rect = Rect::from_xywh(10.0, 20.0, 100.0, 50.0);
        assert!(rect.contains(Point::new(10.0, 20.0)));
        assert!(rect.contains(Point::new(109.9, 69.9)));
        assert!(!rect.contains(Point::new(110.0, 70.0)));
    }

    #[test]
    fn rect_intersect_clamps_to_overlap()
    {
        let a = Rect::from_xywh(0.0, 0.0, 100.0, 100.0);
        let b = Rect::from_xywh(50.0, 50.0, 100.0, 100.0);
        let hit = a.intersect(b);
        assert_eq!(hit.min, Point::new(50.0, 50.0));
        assert_eq!(hit.max, Point::new(100.0, 100.0));
    }

    #[test]
    fn constraints_deflate_never_goes_negative()
    {
        let c = Constraints::loose(Size::new(10.0, 10.0));
        let d = c.deflate(EdgeInsets::all(20.0));
        assert_eq!(d.max, Size::ZERO);
        assert_eq!(d.min, Size::ZERO);
    }

    #[test]
    fn align_offsets()
    {
        assert_eq!(Align::Start.offset(100.0, 20.0), 0.0);
        assert_eq!(Align::Center.offset(100.0, 20.0), 40.0);
        assert_eq!(Align::End.offset(100.0, 20.0), 80.0);
        assert_eq!(Align::Stretch.offset(100.0, 20.0), 0.0);
    }
}