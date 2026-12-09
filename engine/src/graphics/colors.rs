use raylib::prelude::Color as RaylibColor;


pub enum ColorError {
    BadHexString(&'static str)
}


// Hex value lookup for converting hex strings to text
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

    // Convert string characters into numbers (or byte slice)
    let string_bytes = s.as_bytes();
    if string_bytes.is_empty() {
        return Err(ColorError::BadHexString("No value provided"));
    }
   
    // Skip the pound sign if it's in the string
    let digits: &[u8];
    if let Some(b'#') = string_bytes.iter().next() {
        digits = &string_bytes[1..];
    }
    else {
        digits = &string_bytes;
    }
   
    // Get the length of the string.
    let n = digits.len();
    if n != 3 && n != 4 && n != 6 && n != 8 {
        return Err(ColorError::BadHexString("Invalid input string length"));
    }

    // Verify that the characters are valid
    for &character in digits {
        if HEX_VALS[character as usize] == 255 {
            return Err(
                ColorError::BadHexString("Invalid hex character found"));
        }
    }

    // Function for looking up the value of the hex character
    fn pair(hex_sl: &[u8], i: usize) -> u8 {
        let n = i * 2;
        HEX_VALS[hex_sl[n] as usize] * 16 + HEX_VALS[hex_sl[n + 1] as usize]
    }

    fn from_single_char(hex_sl: &[u8], i: usize) -> u8 {
        HEX_VALS[hex_sl[i] as usize] * 0x11
    }

    let mut rgba: [u8;4] = [255;4];
    let mut calc: fn(&[u8], usize) -> u8 = pair;

    if n <= 4 {
        calc = from_single_char;
    }

    if n == 4 || n == 8 {
        rgba[3] = calc(digits, 3); 
    }
   
    for i in 0..3 {
        rgba[i] = calc(digits, i);
    }

    // Convert to RGB values.
    /* 
    let ret_val = Ok(match n {
        3 => (
            from_single_char(digits, 0),
            from_single_char(digits, 1),
            from_single_char(digits, 2),
            255,
        ),
        4 => (
            from_single_char(digits, 0),
            from_single_char(digits, 1),
            from_single_char(digits, 2),
            from_single_char(digits, 3),
        ),
        6 => (
            pair(digits, 0), 
            pair(digits, 1), 
            pair(digits, 2), 
            255,
        ),
        _ => (
            pair(digits, 0), 
            pair(digits, 1), 
            pair(digits, 2), 
            pair(digits, 3),
        ),
    });
    */

    let ret_val: (u8, u8, u8, u8) = rgba.into();
    Ok(ret_val)

}


pub fn hex_str_to_rgba_old(s: &str) -> Result<(u8, u8, u8, u8), ColorError> {

    fn pair(b: &[u8], i: usize) -> u8 {
        HEX_VALS[b[i] as usize] * 16 + HEX_VALS[b[i + 1] as usize]
    }   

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
        match hex_str_to_rgba(col_str) {
            Ok(d) => Self::Rgba(d.0, d.1, d.2, d.3),
            Err(_) => Self::WHITE
        } 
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


