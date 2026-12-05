use raylib::prelude::Color as RaylibColor;
use std::collections::VecDeque;


pub enum ColorError {
    BadHexString(&'static str)
}


const VALID_HEX_CHARS: [char;6] = ['A', 'B', 'C', 'D', 'E', 'F'];


pub fn hex_str_to_rgba(col_str: &str) -> Result<(u8, u8, u8, u8), ColorError> {

    let mut stack: [u8;8] = [0;8];
    let mut stack_height: usize = 0; 
    let mut hex_val: u8;

    for ch in col_str.chars() {
        
        if ch == '#' { continue };
        
        let upper_char = &ch.to_ascii_uppercase();
        
        if ch.is_alphabetic() && VALID_HEX_CHARS.contains(upper_char) {
            
            let index_opt = VALID_HEX_CHARS
                .iter()
                .position(|c| c == upper_char);

            match index_opt {
                Some(i) => {
                    hex_val = (i as u8) + 10;
                    stack[stack_height] = hex_val;
                },
                None => {
                    return Err(ColorError::BadHexString("Invalid hex string"))
                }
            }
        }
        else if ch.is_numeric() {
            hex_val = ch as u8 - b'0';
            stack[stack_height] = hex_val;
        }

        stack_height += 1;
    
    };

    let mut r: u8 = 0;  
    let mut g: u8 = 0;  
    let mut b: u8 = 0;  
    let mut a: u8 = 255;  
    let mut double_values: bool = false;

    // Calculate hex values here
    if stack_height == 3 || stack_height == 4 {
        double_values = true; 
    }
    else if !(stack_height == 6 || stack_height == 8) {
        return Err(ColorError::BadHexString(
                "Invalid number of characters in hex string"));

    }

    for i in (0..stack_height).step_by(2) {
        
        let first: u8 = (stack[i] as u8) * 16; 
        let second: u8; 
        
        if !double_values {
            second = stack[i + 1];
        }
        else {
            second = stack[i];
        }

        let value = first + second;

        if i < 2 {
            r = value;
        }
        else if i < 4 {
            g = value;
        }
        else if i < 6 {
            b = value;
        }
        else if i < 8 {
            a = value;
        }

    }

    println!("RGBA: {r}, {g}, {b}, {a}");

    Ok((r, g, b, a))

}


pub enum Color {
    WHITE,
    BLACK,
    RED,
    GREEN,
    BLUE,
    Rgb(u8, u8, u8),
    Rgba(u8, u8, u8, u8)
}

impl Color {
    
    pub fn to_rgb(self) -> ColorRgba {
        
        match self {
            Color::WHITE => ColorRgba::WHITE,
            Color::BLACK => ColorRgba::BLACK,
            Color::RED => ColorRgba::RED,
            Color::GREEN => ColorRgba::GREEN,
            Color::BLUE => ColorRgba::BLUE,
            Color::Rgb(r, g, b) => ColorRgba {
                r, g, b, a: 255
            },
            Color::Rgba(r, g, b, a) => ColorRgba {
                r, g, b, a
            }
        } 

    } 

    // Returns a Color::Rgba enum variant from a hex string
    pub fn from_hex_str(col_str: &str) -> Self {
        
        Color::WHITE

    }

}


pub struct ColorRgba {
    r: u8,
    g: u8,
    b: u8,
    a: u8
}

impl ColorRgba {
   
    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r, g, b, a 
        }
    }

    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            r, g, b, a: 255 
        }
    }

    pub const BLACK: Self = Self {
        r: 0, g: 0, b: 0, a: 255
    };

    pub const WHITE: Self = Self {
        r: 255, g: 255, b: 255, a: 255
    };

    pub const RED: Self = Self {
        r: 255, g: 0, b: 0, a: 255
    };

    pub const GREEN: Self = Self {
        r: 0, g: 255, b: 0, a: 255
    };

    pub const BLUE: Self = Self {
        r: 0, g: 0, b: 255, a: 255
    };

    pub fn to_raylib_color(self) -> RaylibColor {
        RaylibColor {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a
        }
    }

}


#[cfg(test)]
mod tests {
    
    use super::*;

    #[test]
    fn color_enum_to_color_rgb() {
   
        // Create an enum, then convert it into a struct 
        let col: Color = Color::WHITE;
        let rgb: ColorRgba = col.to_rgb();
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 255);
        assert_eq!(rgb.b, 255);
        assert_eq!(rgb.a, 255);

    }

}


