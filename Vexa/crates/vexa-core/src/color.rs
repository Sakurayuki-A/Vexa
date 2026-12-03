#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color
{
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color
{
    pub const TRANSPARENT: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };

    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    pub const fn linear(r: f32, g: f32, b: f32, a: f32) -> Self
    {
        Self { r, g, b, a }
    }

    pub fn rgba_u8(r: u8, g: u8, b: u8, a: u8) -> Self
    {
        Self::linear(
            srgb_to_linear(u8_to_unit(r)),
            srgb_to_linear(u8_to_unit(g)),
            srgb_to_linear(u8_to_unit(b)),
            u8_to_unit(a),
        )
    }

    pub fn rgb_u8(r: u8, g: u8, b: u8) -> Self
    {
        Self::rgba_u8(r, g, b, 255)
    }

    pub fn hex_rgb(hex: u32) -> Self
    {
        Self::rgb_u8(
            ((hex >> 16) & 0xFF) as u8,
            ((hex >> 8) & 0xFF) as u8,
            (hex & 0xFF) as u8,
        )
    }

    pub fn hex_rgba(hex: u32) -> Self
    {
        Self::rgba_u8(
            ((hex >> 24) & 0xFF) as u8,
            ((hex >> 16) & 0xFF) as u8,
            ((hex >> 8) & 0xFF) as u8,
            (hex & 0xFF) as u8,
        )
    }

    pub fn with_alpha(self, alpha: f32) -> Self
    {
        Self { a: alpha.clamp(0.0, 1.0), ..self }
    }

    pub fn scale_alpha(self, factor: f32) -> Self
    {
        self.with_alpha(self.a * factor)
    }

    pub fn to_array(self) -> [f32; 4]
    {
        [self.r, self.g, self.b, self.a]
    }

    pub fn premultiplied(self) -> [f32; 4]
    {
        [self.r * self.a, self.g * self.a, self.b * self.a, self.a]
    }

    pub fn lerp(self, other: Self, t: f32) -> Self
    {
        let t = t.clamp(0.0, 1.0);
        Self::linear(
            self.r + (other.r - self.r) * t,
            self.g + (other.g - self.g) * t,
            self.b + (other.b - self.b) * t,
            self.a + (other.a - self.a) * t,
        )
    }
}

impl Default for Color
{
    fn default() -> Self
    {
        Self::TRANSPARENT
    }
}

fn u8_to_unit(value: u8) -> f32
{
    value as f32 / 255.0
}

fn srgb_to_linear(value: f32) -> f32
{
    if value <= 0.04045
    {
        value / 12.92
    }
    else
    {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn white_stays_white()
    {
        let color = Color::rgba_u8(255, 255, 255, 255);
        assert!((color.r - 1.0).abs() < 1e-5);
        assert!((color.a - 1.0).abs() < 1e-5);
    }

    #[test]
    fn mid_gray_is_linearized()
    {
        let color = Color::rgb_u8(128, 128, 128);
        assert!(color.r < 0.25);
        assert!(color.r > 0.2);
    }

    #[test]
    fn alpha_clamps()
    {
        assert_eq!(Color::WHITE.with_alpha(2.0).a, 1.0);
        assert_eq!(Color::WHITE.with_alpha(-1.0).a, 0.0);
    }

    #[test]
    fn hex_parsing()
    {
        let color = Color::hex_rgba(0x336699FF);
        assert!((color.b - Color::rgb_u8(0x33, 0x66, 0x99).b).abs() < 1e-6);
        assert!((color.a - 1.0).abs() < 1e-6);
    }
}