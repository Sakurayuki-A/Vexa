use crate::geometry::Point;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers
{
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub logo: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton
{
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key
{
    Tab,
    Enter,
    Escape,
    Backspace,
    Delete,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Home,
    End,
    PageUp,
    PageDown,
    Space,
    Character(char),
    Function(u8),
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImeEvent
{
    Enabled,
    Preedit(String, Option<(usize, usize)>),
    Commit(String),
    Disabled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UiEvent
{
    MouseMove
    {
        pos: Point,
    },
    MouseDown
    {
        pos: Point,
        button: MouseButton,
    },
    MouseUp
    {
        pos: Point,
        button: MouseButton,
    },
    MouseLeave,
    Wheel
    {
        delta: Point,
    },
    KeyDown
    {
        key: Key,
        modifiers: Modifiers,
        repeat: bool,
    },
    KeyUp
    {
        key: Key,
        modifiers: Modifiers,
    },
    Text(String),
    Ime(ImeEvent),
    Focus(bool),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventResponse
{
    pub consumed: bool,
    pub request_layout: bool,
    pub request_paint: bool,
}

impl EventResponse
{
    pub const NONE: Self = Self {
        consumed: false,
        request_layout: false,
        request_paint: false,
    };

    pub const CONSUMED: Self = Self {
        consumed: true,
        request_layout: false,
        request_paint: false,
    };

    pub const PAINT: Self = Self {
        consumed: false,
        request_layout: false,
        request_paint: true,
    };

    pub const LAYOUT: Self = Self {
        consumed: false,
        request_layout: true,
        request_paint: true,
    };

    pub fn consume(mut self) -> Self
    {
        self.consumed = true;
        self
    }

    pub fn paint(mut self) -> Self
    {
        self.request_paint = true;
        self
    }

    pub fn layout(mut self) -> Self
    {
        self.request_layout = true;
        self.request_paint = true;
        self
    }

    pub fn merge(self, other: Self) -> Self
    {
        Self {
            consumed: self.consumed || other.consumed,
            request_layout: self.request_layout || other.request_layout,
            request_paint: self.request_paint || other.request_paint,
        }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn merge_accumulates_flags()
    {
        let merged = EventResponse::PAINT.merge(EventResponse::CONSUMED);
        assert!(merged.consumed);
        assert!(merged.request_paint);
        assert!(!merged.request_layout);
    }
}