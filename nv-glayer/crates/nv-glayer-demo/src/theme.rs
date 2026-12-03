use vexa_core::Color;

pub struct Theme
{
    pub background: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub spacing_sm: f32,
    pub spacing_md: f32,
    pub spacing_lg: f32,
    pub font_sm: f32,
    pub font_md: f32,
    pub font_lg: f32,
    pub font_xl: f32,
    pub control_height: f32,
}

impl Theme
{
    pub fn light() -> Self
    {
        Self {
            background: Color::WHITE,
            border: Color::hex_rgb(0xE6E6E6),
            text: Color::BLACK,
            text_muted: Color::hex_rgb(0x666666),
            spacing_sm: 8.0,
            spacing_md: 14.0,
            spacing_lg: 22.0,
            font_sm: 12.0,
            font_md: 14.0,
            font_lg: 18.0,
            font_xl: 26.0,
            control_height: 36.0,
        }
    }
}

impl Default for Theme
{
    fn default() -> Self
    {
        Self::light()
    }
}