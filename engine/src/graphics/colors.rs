use raylib::prelude::Color as RaylibColor;
use std::time::Instant;


pub enum ColorError {
    BadHexString(&'static str)
}


const HEX_VALS: [u8; 256] = {
    let mut t = [255u8; 256];

    let mut c = b'0';
    while c <= b'9' {
        t[c as usize] = c - b'0';
        c += 1;
    }

    let mut c = b'a';
    while c <= b'f' {
        t[c as usize] = c - b'a' + 10;
        c += 1;
    }

    let mut c = b'A';
    while c <= b'F' {
        t[c as usize] = c - b'A' + 10;
        c += 1;
    }

    t

};


pub fn hex_str_to_rgba(s: &str) -> Result<(u8, u8, u8, u8), ColorError> {

    fn pair(b: &[u8], i: usize) -> u8 {
        HEX_VALS[b[i] as usize] * 16 + HEX_VALS[b[i + 1] as usize]
    }   

    let start = Instant::now();

    // AI generated solution to compare against
    // my own logic.
    let string_bytes = s.as_bytes();
    if string_bytes.is_empty() {
        return Err(ColorError::BadHexString("No value provided"));
    }
    
    let digits: &[u8];
    if let Some(b'#') = string_bytes.iter().next() {
        digits = &string_bytes[1..];
    }
    else {
        digits = &string_bytes;
    }
    
    let n = digits.len();
    if n != 3 && n != 4 && n != 6 && n != 8 {
        return Err(ColorError::BadHexString("Invalid input string length"));
    }

    // Validate
    for &character in digits {
        if HEX_VALS[character as usize] == 255 {
            return Err(
                ColorError::BadHexString("Invalid hex character found"));
        }
    }

    let ret_val = Ok(match n {
        3 => (
            HEX_VALS[digits[0] as usize] * 0x11,
            HEX_VALS[digits[1] as usize] * 0x11,
            HEX_VALS[digits[2] as usize] * 0x11,
            255,
        ),
        4 => (
            HEX_VALS[digits[0] as usize] * 0x11,
            HEX_VALS[digits[1] as usize] * 0x11,
            HEX_VALS[digits[2] as usize] * 0x11,
            HEX_VALS[digits[3] as usize] * 0x11,
        ),
        6 => (
            pair(digits, 0), 
            pair(digits, 2), 
            pair(digits, 4), 
            255,
        ),
        _ => (
            pair(digits, 0), 
            pair(digits, 2), 
            pair(digits, 4), 
            pair(digits, 6),
        ),
    });

    let end_time = start.elapsed();
    println!("Run time: {end_time:?}");
    
    ret_val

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


