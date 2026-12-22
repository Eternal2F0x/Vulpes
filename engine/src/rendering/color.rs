#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {

    // Classic Colors
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0, a:255 };
    pub const WHITE: Self = Self { r: 255, g: 255, b: 255, a:255 };
    pub const RED: Self = Self { r: 255, g: 0, b: 0, a:255 };
    pub const GREEN: Self = Self { r: 0, g: 255, b: 0, a:255 };
    pub const BLUE: Self = Self { r: 0, g: 0, b: 255, a:255 };
    pub const TRANSPARENT: Self = Self { r: 0, g: 0, b: 0, a: 0};
    pub const YELLOW: Self = Self {r: 255, g: 255, b: 0, a: 255};
    pub const PURPLE: Self = Self {r: 255, g: 0, b:255, a: 255};

    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}
