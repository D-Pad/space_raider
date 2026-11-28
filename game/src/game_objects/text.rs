

use crate::game_objects::drawable::Drawable;
use engine::graphics::colors::Color;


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
    text: &'static str,
    color: Color,
    size: FontSize,
}

impl GameText {

    pub fn new(text: &'static str, color: Color, size: FontSize) -> Self {
        Self { text, color, size }
    } 

    pub fn color_text(text: &'static str, color: Color) -> Self {
        Self::new(text, color, FontSize::MEDIUM)
    }

    pub fn plain(text: &'static str) -> Self {
        Self::new(text, Color::WHITE, FontSize::MEDIUM)
    }

}


