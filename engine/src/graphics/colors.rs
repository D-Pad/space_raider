use raylib::prelude::Color as RaylibColor;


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


/// # Color Definitions
/// Colors 0-F are read from the text file that contains hex color strings
const COLOR_DEFINITIONS: [(u8, u8, u8, u8);16] = {

    let file_contents = include_bytes!("../../System_Settings.txt");
    let num_bytes = file_contents.len();
    let mut color_arr = [(0, 0, 0, 0);16]; 
    let mut color_index: usize = 0;

    // Create a variable for tracking byte index.
    let mut byte_index: usize = 0;
   
    // Buffer for storing hex string values
    let mut string_buffer: [u8;8] = [255;8];
    let mut buffer_index: usize = 0;

    // State tracking variables
    let mut is_recording: bool = false;

    let mut r: u8;
    let mut g: u8;
    let mut b: u8;
    let mut a: u8;

    // Local functions
    const fn double_val(x: u8, y: u8) -> u8 {
        (x * 16) + y
    }

    const fn single_hex_val(x: u8) -> u8 {
        double_val(x, x) 
    }

    const fn symbol_allowed(s: u8) -> bool {
        s == b'\n' || 
        s == b'#'  || 
        s == b','
    }

    while byte_index < num_bytes {
 
        let c = file_contents[byte_index];
        let hex_byte_value: u8 = HEX_VALS[c as usize];
        let is_valid_hex: bool = hex_byte_value != 255; 
        let is_newline: bool = c == 10;

        // Allow # signs
        if hex_byte_value == 255 && !symbol_allowed(c) {
            panic!("Invalid hex character");
        }

        if is_recording && c == b'#' {
            panic!("Found non hex character while parsing hex color string"); 
        }

        // Process buffer on newline, or at end of file
        let end_of_file: bool = byte_index == num_bytes - 1;
        let final_char: bool = buffer_index == 8;
        if is_newline || end_of_file || final_char {
            
            match buffer_index {
                
                3 => {
                    r = single_hex_val(string_buffer[0]);
                    g = single_hex_val(string_buffer[1]);
                    b = single_hex_val(string_buffer[2]);
                    a = 255; 
                },

                4 => {
                    r = single_hex_val(string_buffer[0]);
                    g = single_hex_val(string_buffer[1]);
                    b = single_hex_val(string_buffer[2]);
                    a = single_hex_val(string_buffer[3]);
                },

                6 => {
                    r = double_val(string_buffer[0], string_buffer[1]);
                    g = double_val(string_buffer[2], string_buffer[3]);
                    b = double_val(string_buffer[4], string_buffer[5]);
                    a = 255;
                },

                8 => {
                    r = double_val(string_buffer[0], string_buffer[1]);
                    g = double_val(string_buffer[2], string_buffer[3]);
                    b = double_val(string_buffer[4], string_buffer[5]);
                    a = double_val(string_buffer[6], string_buffer[7]);
                },

                _ => {
                    panic!("Invalid number of hex characters");
                }
            }

            // Reset the buffer
            let mut i: usize = 0;
            while i < string_buffer.len() {
                string_buffer[i] = 255;
                i += 1;
            }

            color_arr[color_index] = (r, g, b, a);
            color_index += 1;
            buffer_index = 0;
            is_recording = false;
        
        }

        else if is_valid_hex {
            if !is_recording {
                is_recording = true;
            }
            string_buffer[buffer_index] = hex_byte_value;
            buffer_index += 1;
        }

        else if hex_byte_value < 255 {
            panic!("Invalid hex character detected"); 
        } 

        byte_index += 1;

    };

    color_arr

};


// --------------------------- Run time functions -------------------------- //
pub enum ColorError {
    BadHexString(&'static str),
    InvalidInteger(&'static str)
}


fn hex_str_to_rgba(s: &str) -> Result<(u8, u8, u8, u8), ColorError> {
    // Convert string characters into numbers (or byte slice)
    let string_bytes = s.as_bytes();
    hex_arr_to_rgba(&string_bytes)
}

fn hex_val_from_str(s: &str) {}

/// # Hex Array to RGBA values
/// Takes a reference to a u8 array and converts it into RGBA values.
///
/// ## Arguments 
/// ### arr: 
/// A byte slice to be converted into RGBA values. Usually taken from a string
/// of hex characters. 
/// **Example**:
/// ```
/// let hex_string: &'static u8 = "#FF1100";
/// let arr: &[u8] = hex_string.as_bytes();
/// let _ = hex_arr_to_rgba(arr);
/// ```
fn hex_arr_to_rgba(arr: &[u8]) -> Result<(u8, u8, u8, u8), ColorError> {

    // Convert string characters into numbers (or byte slice)
    if arr.is_empty() {
        return Err(ColorError::BadHexString("No value provided"));
    }
 
    // Skip the pound sign if it's in the string
    let digits: &[u8];
    if let Some(b'#') = arr.iter().next() {
        digits = &arr[1..];
    }
    else {
        digits = &arr;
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
    X0,
    X1,
    X2,
    X3, 
    X4,
    X5,
    X6,
    X7,
    X8,
    X9,
    XA,
    XB, 
    XC,
    XD,
    XE,
    XF,
    Rgb(u8, u8, u8),
    Rgba(u8, u8, u8, u8)
}

impl Color {
    
    pub fn to_rgb(self) -> ColorRgba {
        match self {
            Self::X0 => ColorRgba::ANSI_0,
            Self::X1 => ColorRgba::ANSI_1,
            Self::X2 => ColorRgba::ANSI_2,
            Self::X3 => ColorRgba::ANSI_3,
            Self::X4 => ColorRgba::ANSI_4,
            Self::X5 => ColorRgba::ANSI_5,
            Self::X6 => ColorRgba::ANSI_6,
            Self::X7 => ColorRgba::ANSI_7,
            Self::X8 => ColorRgba::ANSI_8,
            Self::X9 => ColorRgba::ANSI_9,
            Self::XA => ColorRgba::ANSI_A,
            Self::XB => ColorRgba::ANSI_B,
            Self::XC => ColorRgba::ANSI_C,
            Self::XD => ColorRgba::ANSI_D,
            Self::XE => ColorRgba::ANSI_E,
            Self::XF => ColorRgba::ANSI_F,
            Self::Rgb(r, g, b) => ColorRgba::rgb(r, g, b),
            Self::Rgba(r, g, b, a) => ColorRgba::rgba(r, g, b, a),
        }
    }

    pub fn from_int(n: u8) -> Result<Self, ColorError> {
        
        Ok(match n {
            0x0 => Self::X0,
            0x1 => Self::X1,
            0x2 => Self::X2,
            0x3 => Self::X3,
            0x4 => Self::X4,
            0x5 => Self::X5,
            0x6 => Self::X6,
            0x7 => Self::X7,
            0x8 => Self::X8,
            0x9 => Self::X9,
            0xA => Self::XA,
            0xB => Self::XB,
            0xC => Self::XC,
            0xD => Self::XD,
            0xE => Self::XE,
            0xF => Self::XF,
            _ => {
                return Err(ColorError::InvalidInteger(
                    "Integer must be between 0 through 15 (inclusive)"
                ))
            }
        })

    }

    pub fn from_char(c: char) -> Result<Self, ColorError> {
        
        Ok(match c as u8 {
            b'0' => Self::X0,
            b'1' => Self::X1,
            b'2' => Self::X2,
            b'3' => Self::X3,
            b'4' => Self::X4,
            b'5' => Self::X5,
            b'6' => Self::X6,
            b'7' => Self::X7,
            b'8' => Self::X8,
            b'9' => Self::X9,
            b'A' | b'a' => Self::XA,
            b'B' | b'b' => Self::XB,
            b'C' | b'c' => Self::XC,
            b'D' | b'd' => Self::XD,
            b'E' | b'e' => Self::XE,
            b'F' | b'f' => Self::XF,
            _ => {
                return Err(ColorError::InvalidInteger(
                    "Integer must be between 0 through 15 (inclusive)"
                ))
            }
        })

    }

    // Returns a Color::Rgba enum variant from a hex string  
    pub fn from_hex_str(col_str: &str) -> Self {
        match hex_str_to_rgba(col_str) {
            Ok(d) => Self::Rgba(d.0, d.1, d.2, d.3),
            Err(_) => Self::X7
        } 
    }

    pub const DEFAULT_COLOR_ARRAY: [Self;16] = {
        [
            Color::X0,
            Color::X1,
            Color::X2,
            Color::X3,
            Color::X4,
            Color::X5,
            Color::X6,
            Color::X7,
            Color::X8,
            Color::X9,
            Color::XA,
            Color::XB,
            Color::XC,
            Color::XD,
            Color::XE,
            Color::XF,
        ]
    };

}


pub struct ColorRgba {
    r: u8,
    g: u8,
    b: u8,
    a: u8
}

impl ColorRgba {
  
    pub fn from_tuple(rgba_vals: (u8, u8, u8, u8)) -> Self {
        Self { 
            r: rgba_vals.0, 
            g: rgba_vals.1, 
            b: rgba_vals.2, 
            a: rgba_vals.3 
        }
    }

    pub fn from_hex_str(hex_str: &str) -> Result<Self, ColorError> {
        let vals = hex_str_to_rgba(hex_str)?;
        Ok(Self::from_tuple(vals))
    }

    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub fn to_tuple(&self) -> (u8, u8, u8, u8) {
        (self.r, self.g, self.b, self.a)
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
    pub const ANSI_0: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x0];
        Self { r, g, b, a }
    };

    pub const ANSI_1: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x1];
        Self { r, g, b, a }
    };

    pub const ANSI_2: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x2];
        Self { r, g, b, a }
    };

    pub const ANSI_3: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x3];
        Self { r, g, b, a }
    };

    pub const ANSI_4: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x4];
        Self { r, g, b, a }
    };

    pub const ANSI_5: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x5];
        Self { r, g, b, a }
    };

    pub const ANSI_6: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x6];
        Self { r, g, b, a }
    };

    pub const ANSI_7: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x7];
        Self { r, g, b, a }
    };

    pub const ANSI_8: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x8];
        Self { r, g, b, a }
    };

    pub const ANSI_9: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0x9];
        Self { r, g, b, a }
    };

    pub const ANSI_A: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0xA];
        Self { r, g, b, a }
    };

    pub const ANSI_B: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0xB];
        Self { r, g, b, a }
    };

    pub const ANSI_C: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0xC];
        Self { r, g, b, a }
    };

    pub const ANSI_D: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0xD];
        Self { r, g, b, a }
    };

    pub const ANSI_E: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0xE];
        Self { r, g, b, a }
    };

    pub const ANSI_F: Self = {
        let (r, g, b, a) = COLOR_DEFINITIONS[0xF];
        Self { r, g, b, a }
    };

    pub const DEFAULT_COLOR_ARRAY: [Self;16] = {
        [
            Self::ANSI_0,
            Self::ANSI_1,
            Self::ANSI_2,
            Self::ANSI_3,
            Self::ANSI_4,
            Self::ANSI_5,
            Self::ANSI_6,
            Self::ANSI_7,
            Self::ANSI_8,
            Self::ANSI_9,
            Self::ANSI_A,
            Self::ANSI_B,
            Self::ANSI_C,
            Self::ANSI_D,
            Self::ANSI_E,
            Self::ANSI_F,
        ]
    };

}

impl std::fmt::Display for ColorRgba {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, 
            "(r: {}, g: {}, b: {}, a: {})", 
            self.r, 
            self.g, 
            self.b, 
            self.a
        )
    }
}


// ------------------------ TESTS AND BENCHMARKS --------------------------- //
/// # Hex String to Color Benchmark Function
/// Benchmark functions are used by the benchmark crate.
pub fn hex_str_bench() -> Result<(), &'static str> {
   
    const TEST_STRINGS: [&'static str; 8] = [
        "#FF1100",
        "#77DD22CC",
        "#39A",
        "#B8C4",
        "9944DD",
        "33AA99FF",
        "C91",
        "D89F"
    ];

    let start = std::time::Instant::now();
    for _ in 0..0xFFFF {
        for s in TEST_STRINGS {
            if let Err(_) = hex_str_to_rgba(s) {
                return Err("hex_str_bench: Encountered error on benchmark")
            }
        }
    }
    let end: std::time::Duration = start.elapsed();
    
    println!("HEX string to color bench result: {end:?}"); 

    Ok(())

}


#[cfg(test)]
mod tests {
    
    use super::*;

    #[test]
    fn color_enum_to_color_rgb() {
   
        let col: Color = Color::Rgba(255, 255, 255, 255);
        let rgb: ColorRgba = col.to_rgb();
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 255);
        assert_eq!(rgb.b, 255);
        assert_eq!(rgb.a, 255);

    }

}


