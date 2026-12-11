use raylib::prelude::Color as RaylibColor;


const NUM_ROWS: usize = 16;
const NUM_COLUMNS: usize = 8;

const VALUES: [ColorRgba;16] = {

    let file_contents = include_bytes!("hex_colors.txt");
    let mut arr: [ColorRgba;NUM_ROWS] = [ColorRgba::WHITE;NUM_ROWS]; 
    let num_bytes = file_contents.len();

    let mut string_buffer: [u8;8] = [0;8];
    let mut byte_index: usize = 0;
    let mut buffer_index: usize = 0;

    loop {
  
        let c = file_contents[byte_index];
        
        if c == 35 {
            continue;
        }

        else if c == 10 {
            // process buffer here
        }

        byte_index += 1;
        if byte_index >= num_bytes {
            break;
        }

        string_buffer[buffer_index] = c;
        buffer_index += 1;

    };

    arr

};





// Change this later to load from a config file 
const CUSTOM_COLORS: [&'static str; 16] = [
    "#000",     // 0 Black 
    "#F00",     // 1 Red
    "#0F0",     // 2 Green
    "#FF0",     // 3 Yellow 
    "#00F",     // 4 Blue
    "#F0F",     // 5 Magenta
    "#0FF",     // 6 Cyan
    "#FFF",     // 7 White
    "#333",     // 8 Dark Gray 
    "#E2725B",  // 9 Terracotta 
    "#B1FF00",  // A Lime 
    "#FFD700",  // B Gold 
    "#007DFF",  // C Sky Blue
    "#FC4AFF",  // D Pink 
    "#00FFD5",  // E Teal 
    "#EEE",     // F Light Gray
];


// Hex value lookup for converting hex strings to text
pub const HEX_VALS: [u8; 256] = {
    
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


pub enum ColorError {
    BadHexString(&'static str)
}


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

    let ret_val: (u8, u8, u8, u8) = rgba.into();
    
    Ok(ret_val)

}


pub enum Color {
    Black,
    Red,
    Green,
    Yellow, 
    Blue,
    Magenta,
    Cyan,
    White,
    DarkGray,
    Terecotta,
    Lime,
    Gold,
    SkyBlue,
    Pink,
    Teal,
    LightGray,
    Rgb(u8, u8, u8),
    Rgba(u8, u8, u8, u8)
}

impl Color {
    
    pub fn to_rgb(self) -> ColorRgba {
        
        match self {
           
            // Default colors
            Color::Black => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x0]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::BLACK 
                }
            },
            Color::Red => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x1]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::RED 
                }
            },
            Color::Green => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x2]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::GREEN 
                }
            },
            Color::Yellow => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x3]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::YELLOW 
                }
            },
            Color::Blue => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x4]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::BLUE 
                }
            },
            Color::Magenta => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x5]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::MAGENTA 
                }
            },
            Color::Cyan => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x6]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::MAGENTA 
                }
            },
            Color::White => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x7]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::WHITE
                }
            },
            Color::DarkGray => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x8]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::DARK_GRAY
                }
            },
            Color::Terecotta => {
                match hex_str_to_rgba(CUSTOM_COLORS[0x9]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::TERRACOTTA
                }
            },
            Color::Lime => {
                match hex_str_to_rgba(CUSTOM_COLORS[0xA]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::LIME
                }
            },
            Color::Gold => {
                match hex_str_to_rgba(CUSTOM_COLORS[0xB]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::GOLD
                }
            },
            Color::SkyBlue => {
                match hex_str_to_rgba(CUSTOM_COLORS[0xC]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::SKY_BLUE
                }
            },
            Color::Pink => {
                match hex_str_to_rgba(CUSTOM_COLORS[0xD]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::PINK
                }
            },
            Color::Teal => {
                match hex_str_to_rgba(CUSTOM_COLORS[0xE]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::TEAL
                }
            },
            Color::LightGray => {
                match hex_str_to_rgba(CUSTOM_COLORS[0xF]) {
                    Ok(v) => ColorRgba::from_tuple((v.0, v.1, v.2, v.3)),
                    Err(_) => ColorRgba::LIGHT_GRAY
                }
            },

            // Custom colors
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
  
    pub fn from_tuple(rgba_vals: (u8, u8, u8, u8)) -> Self {
        Self { r: rgba_vals.0, g: rgba_vals.1, b: rgba_vals.2, a: rgba_vals.3 }
    }

    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub fn to_raylib_color(self) -> RaylibColor {
        RaylibColor {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a
        }
    }

    // Constant colors
    pub const BLACK: Self = Self { r: 0,   g: 0,   b: 0,   a: 255 };
    pub const RED: Self = Self { r: 170, g: 0,   b: 0,   a: 255 };
    pub const GREEN: Self = Self { r: 0,   g: 170, b: 0,   a: 255 };
    pub const YELLOW: Self = Self { r: 170, g: 85,  b: 0,   a: 255 };
    pub const BLUE: Self = Self { r: 0,   g: 0,   b: 170, a: 255 };
    pub const MAGENTA: Self = Self { r: 170, g: 0,   b: 170, a: 255 };
    pub const CYAN: Self = Self { r: 0,   g: 170, b: 170, a: 255 };
    pub const WHITE: Self = Self { r: 170, g: 170, b: 170, a: 255 };

    pub const DARK_GRAY: Self = Self { r: 85,  g: 85,  b: 85,  a: 255 };
    pub const TERRACOTTA: Self = Self { r: 204, g: 78,  b: 54,  a: 255 };
    pub const LIME: Self = Self { r: 85,  g: 255, b: 85,  a: 255 };
    pub const GOLD: Self = Self { r: 255, g: 215, b: 0,   a: 255 };
    pub const SKY_BLUE: Self = Self { r: 85,  g: 170, b: 255, a: 255 };
    pub const PINK: Self = Self { r: 255, g: 105, b: 180, a: 255 };
    pub const TEAL: Self = Self { r: 0,   g: 128, b: 128, a: 255 };
    pub const LIGHT_GRAY: Self = Self { r: 211, g: 211, b: 211, a: 255 };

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


