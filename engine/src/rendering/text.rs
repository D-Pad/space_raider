

use crate::graphics::colors::Color;


pub enum FontSize {
    SMALL,
    MEDIUM,
    LARGE,
    Custom(i32)
}

impl FontSize {
    pub fn size(self) -> i32 {
        match self {
            Self::SMALL => 20,
            Self::MEDIUM => 40,
            Self::LARGE => 60,
            Self::Custom(n) => n
        }
    }
}


pub struct GameText {
    text: String,
    color: Color,
    size: FontSize,
}

impl GameText {

    pub fn new(text: String, color: Color, size: FontSize) -> Self {
        Self { text, color, size }
    } 

    pub fn default() -> Self {
        Self { text: String::new(), color: Color::X7, size: FontSize::MEDIUM }
    }

    pub fn color_text(text: String, color: Color) -> Self {
        Self::new(text, color, FontSize::MEDIUM)
    }

    pub fn plain(text: String) -> Self {
        Self::new(text, Color::X7, FontSize::MEDIUM)
    }

}


