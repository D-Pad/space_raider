use raylib::prelude::Color as RaylibColor;


const COLOR_DEFINITIONS: [(u8, u8, u8, u8);16] = {

    let file_contents = include_bytes!("hex_colors.txt");
    let mut color_arr = [(0, 0, 0, 0);16]; 
    let num_bytes = file_contents.len();
    let mut color_index: usize = 0;

    // Create a variable for tracking byte index.
    let mut byte_index: usize = 0;
   
    // Buffer for storing hex string values
    let mut string_buffer: [u8;8] = [255;8];
    let mut buffer_index: usize = 0;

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

    const fn zero_to_nine(n: u8) -> bool {
        48 <= n && n <= 57 
    }

    const fn a_to_f(n: u8) -> bool {
        (65 <= n && n <= 70) || (97 <= n && n <= 102)
    }

    while byte_index < num_bytes {
 
        let c = file_contents[byte_index];
        let is_zero_through_nine = zero_to_nine(c);
        let is_a_to_f = a_to_f(c);

        let is_newline: bool = c == 10;

        let hex_byte_value: u8 = {
            if is_zero_through_nine {
                c - 48
            }
            else if is_a_to_f {
                if c <= 70 {
                    c - 55
                }
                else {
                    c - 87 
                }
            }
            else if c == 35 || c == 10 {
                255 
            }
            else {
                panic!("Invalid hex character");
            }
        };
            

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
        
        }

        else if is_zero_through_nine || is_a_to_f {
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


fn hex_str_to_rgba(s: &str) -> Result<(u8, u8, u8, u8), ColorError> {
    // Convert string characters into numbers (or byte slice)
    let string_bytes = s.as_bytes();
    hex_arr_to_rgba(&string_bytes)
}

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
    Color0,
    Color1,
    Color2,
    Color3, 
    Color4,
    Color5,
    Color6,
    Color7,
    Color8,
    Color9,
    ColorA,
    ColorB, 
    ColorC,
    ColorD,
    ColorE,
    ColorF,
    Rgb(u8, u8, u8),
    Rgba(u8, u8, u8, u8)
}

impl Color {
    
    pub fn to_rgb(self) -> ColorRgba {
        match self {
            Self::Color0 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x0]),
            Self::Color1 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x1]),
            Self::Color2 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x2]),
            Self::Color3 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x3]),
            Self::Color4 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x4]),
            Self::Color5 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x5]),
            Self::Color6 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x6]),
            Self::Color7 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x7]),
            Self::Color8 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x8]),
            Self::Color9 => ColorRgba::from_tuple(COLOR_DEFINITIONS[0x9]),
            Self::ColorA => ColorRgba::from_tuple(COLOR_DEFINITIONS[0xA]),
            Self::ColorB => ColorRgba::from_tuple(COLOR_DEFINITIONS[0xB]),
            Self::ColorC => ColorRgba::from_tuple(COLOR_DEFINITIONS[0xC]),
            Self::ColorD => ColorRgba::from_tuple(COLOR_DEFINITIONS[0xD]),
            Self::ColorE => ColorRgba::from_tuple(COLOR_DEFINITIONS[0xE]),
            Self::ColorF => ColorRgba::from_tuple(COLOR_DEFINITIONS[0xF]),
            Self::Rgb(r, g, b) => ColorRgba::rgb(r, g, b),
            Self::Rgba(r, g, b, a) => ColorRgba::rgba(r, g, b, a),
        }
    }

    // Returns a Color::Rgba enum variant from a hex string  
    pub fn from_hex_str(col_str: &str) -> Self {
        match hex_str_to_rgba(col_str) {
            Ok(d) => Self::Rgba(d.0, d.1, d.2, d.3),
            Err(_) => Self::Color7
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
        let (r, g, b, _) = COLOR_DEFINITIONS[0x0];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_1: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x1];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_2: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x2];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_3: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x3];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_4: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x4];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_5: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x5];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_6: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x6];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_7: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x7];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_8: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x8];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_9: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0x9];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_A: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0xA];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_B: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0xB];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_C: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0xC];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_D: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0xD];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_E: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0xE];
        Self { r, g, b, a: 255 }
    };

    pub const ANSI_F: Self = {
        let (r, g, b, _) = COLOR_DEFINITIONS[0xF];
        Self { r, g, b, a: 255 }
    };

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
   
        // Create an enum, then convert it into a struct 
        let col: Color = Color::White;
        let rgb: ColorRgba = col.to_rgb();
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 255);
        assert_eq!(rgb.b, 255);
        assert_eq!(rgb.a, 255);

    }

}


