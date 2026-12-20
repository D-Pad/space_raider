use std::{
    marker::Copy,
    thread::sleep,
    time::Duration
};
use crate::graphics::colors::Color;


/* ========================================================================= * 
 * ------------------------------ MAIN ANIMATOR ---------------------------- *
 * ========================================================================= */ 

trait FrameData {
    fn get_max_active_frames(&self) -> u32;
}


pub enum AnimationError {
    InvalidIndex(&'static str),
    FrameBuildFailure(&'static str)
}


enum AnimationFrame {
    Ascii(AsciiFrame),
    Image(ImageFrame),
}

impl FrameData for AnimationFrame {
    fn get_max_active_frames(&self) -> u32 {
        match self {
            Self::Ascii(frame) => frame.n_frames_active,
            Self::Image(frame) => frame.n_frames_active
        }
    } 
}


pub struct Animator<const N: usize, T: Copy + FrameData> {
    frames: [T;N],
    current_frame_index: usize,
    max_frame_index: usize,
    animation_frame_timer: u32,
}

impl<const N: usize, T: Copy + FrameData> Animator<N, T> {
    
//     pub fn new(
//         frame_data: [(u32, &'static str, &'static str);N], 
//         start: usize, 
//         end: usize
//     ) -> Self {
//         
//         let mut frames: [AsciiFrame;N] = [AsciiFrame::empty();N];
//         for (i, f) in frame_data.iter().enumerate() {
//             frames[i] = AsciiFrame::new(f.1, f.2, f.0);
//         }
// 
//         Self { 
//             frames, 
//             current_frame_index: start,
//             max_frame_index: end,
//             animation_frame_timer: 0
//         } 
//     
//     }

//     pub fn empty() -> Self {
//         Self {
//             frames: [AsciiFrame::empty();N],
//             current_frame_index: 0,
//             max_frame_index: 1,
//             animation_frame_timer: 1
//         }
//     }

    pub fn current_frame(&self) -> &T {
        &self.frames[self.current_frame_index]
    }

    pub fn set_animation_frames(
        &mut self, 
        start: usize, 
        end: usize
    ) -> Result<(), AnimationError> {
        
        if start > end {
            Err(AnimationError::InvalidIndex(
                "Animation frame 'start' cannot be larger than 'end'"))
        }
        else if end > self.frames.len() {
            Err(AnimationError::InvalidIndex(
                "Animation frame 'end' index would be out of bounds"))
        }
        else {
            self.current_frame_index = start;
            self.max_frame_index = end;
            Ok(()) 
        }

    }

    pub fn update_animation_frame(&mut self) {
        
        let n_frames_active = self.current_frame().get_max_active_frames();
        
        if !self.animation_frame_timer < n_frames_active {
            if self.current_frame_index < self.max_frame_index {
                self.current_frame_index += 1; 
            }
            else {
                self.current_frame_index = 0;
            }
        }
        
        self.animation_frame_timer += 1;

    }

}


// ========================================================================= //




/* ========================================================================= * 
 * -------------------------- ASCII ANIMATION TOOLS ------------------------ *
 * ========================================================================= */ 
pub enum AsciiAnimationError {
    InvalidIndex(&'static str),
    FrameBuildFailure(&'static str)
}


/// # Raw Ascii Frame
/// Alias for (n_frames_active, image, color_map) where `n_frames_active: u32`,
/// `image: &'static str`, and `color_map: &'static str`.
/// **Example**:
/// ```
/// let image:     &'static str = r#"
///  * 
/// \|.
///  |/
/// "#;
/// let color_map: &'static str = r#"B
///  1 
/// 221
///  22
/// "#;
/// let n_frames_active: u32 = 10;
/// ```
/// An the image is the raw ascii text, while the "color map" is the color of 
/// each ASCII character. Colors are hex numbers 0-F. The example image above
/// would result in a 'flower' shape where the stems are green (color 2) and 
/// the flower buds are red (color 1). Notice that the very first character
/// in the `color_map` is **B**. This is an optional value that sets the 
/// *default* color for when a text character from `image` has no defined
/// color in the `color_map`. If no default color is provided, then it falls
/// back to `Color::X7` which should be white.
pub type RawAsciiFrame = (u32, &'static str, &'static str);


#[derive(Clone, Copy)]
pub struct AsciiFrame {
    image: &'static str,
    color_map: &'static str,
    n_frames_active: u32
}

impl AsciiFrame {

    // Initializers
    pub fn new(
        image: &'static str, 
        color_map: &'static str, 
        n_frames_active: u32
    ) -> Self {

        if image.lines().count() != color_map.lines().count() {
            panic!("'image' and 'color_map' strings are different lengths");
        };

        Self { 
            image, 
            color_map, 
            n_frames_active 
        }
    
    }

    fn empty() -> Self {
        Self { 
            image: "", 
            color_map: "", 
            n_frames_active: 0 
        }
    }

    // Getter methods 
    pub fn image(&self) -> &'static str {
        self.image
    }

    pub fn color_map(&self) -> &'static str {
        self.color_map
    }

    // Class methods
    fn to_ansi_color_string(self) -> String {
        
        let image_lines: Vec<&'static str> = self.image.lines().collect(); 
        let color_map: Vec<&'static str> = self.color_map.lines().collect(); 
        let mut last_color_code: char = ' ';
        let default_col: String = {
            let col = match self.color_map.chars().next() {
                Some('\n') | None => {
                    Color::X7.to_rgb().to_tuple()
                },
                Some(hex_val) => {
                    match Color::from_hex_char(hex_val) {
                        Ok(v) => v.to_rgb().to_tuple(),
                        Err(_) => Color::X7.to_rgb().to_tuple()
                    }
                }
            };
            format!("\x1b[38;2;{};{};{}m", col.0, col.1, col.2)
        };
        let mut color_string: String = String::from(&default_col);

        for (i, line) in image_lines.iter().enumerate() {
        
            let color_map_line = color_map.get(i);

            for (n, ch) in line.chars().enumerate() {

                let color_line = match color_map_line {
                    Some(line) => line,
                    None => ""
                };
              
                let color_char = match color_line.chars().nth(n) {
                    Some(c) => c,
                    None => ' '
                };

                let should_clear: bool = {
                    (ch.is_whitespace() || color_char == ' ') && 
                    last_color_code != ' '
                };
                
                if should_clear {
                    color_string.push_str(&default_col);
                    last_color_code = ' '; 
                }

                else if n < color_line.len() && color_char != last_color_code {
                    
                    if let Ok(c) = Color::from_hex_char(color_char) {
                        
                        let col = c.to_rgb().to_tuple();
                        let ansi = format!(
                            "\x1b[38;2;{};{};{}m",
                            col.0, col.1, col.2 
                        );

                        color_string.push_str(&ansi);
                        last_color_code = color_char;
                    }
                    else {
                        panic!("Invalid color code detected {}", color_char)
                    };

                };

                color_string.push(ch);
                
            };

            color_string.push('\n');
        
        };
        
        color_string
    
    }

}

impl FrameData for AsciiFrame {
    fn get_max_active_frames(&self) -> u32 {
        self.n_frames_active 
    }
}

/// # ASCII Art Animation Struct
/// Loads a series of ASCII art frames into an object that can keep track 
/// of it's own animation state and update itself when events are triggered.
///
/// ## Parameters
/// ### frames: 
/// An array of `AsciiFrame` structs for rendering and animating 
/// ASCII art. The animation frame buffer simply stores all sets of animation 
/// frames. All related frames should be contiguous.
/// **Example**:
/// ```
/// let idle_frame_1 = AsciiFrame::new(frame_image_1, color_map_1, 10);
/// let idle_frame_2 = AsciiFrame::new(frame_image_2, color_map_2, 10);
/// let death_frame_1 = AsciiFrame::new(frame_image_3, color_map_3, 10);
/// let death_frame_2 = AsciiFrame::new(frame_image_4, color_map_4, 10);
/// 
/// let valid_frame_stack: [AsciiFrame;4] = [
///     idle_frame_1,  // <- The two idle frames are next to each other in 
///     idle_frame_2,  //    the frame buffer.
///     death_frame_1,
///     death_frame_2
/// ];
/// ```
///
/// ### active_frames:
/// The active set of frames to swap between when animating. Literally just a 
/// another slice of the animation frames. This is why it's important that each
/// group of related frames in the frame buffer is contiguous.
/// ```
/// self.active_frames = &self.frames[3..5];
/// ```
///
/// ### current_frame_index: 
/// The index of the current frame within 'active_frames'. Used to return the 
/// currently active animation frame
///
/// ### max_frame_index: 
/// The maximum index that 'current_frame_index' can be before rolling back 
/// to the first frame.
///
/// ### animation_frame_timer:
/// A value for tracking how many frames have passed, since the last animation
/// frame swap. If enough frames have passed to trigger a frame swap, then 
/// this value will be set back to 0, and the next frame is loaded. Value also
/// gets reset when a new set of active frames are loaded (such as when 
/// swapping from moving-left to moving-right animations).
pub type AsciiAnimation<const N: usize> = Animator<N, AsciiFrame>;

impl<const N: usize> Animator<N, AsciiFrame> {
    
    pub fn new(
        frame_data: [(u32, &'static str, &'static str);N], 
        start: usize, 
        end: usize
    ) -> Self {
        
        let mut frames: [AsciiFrame;N] = [AsciiFrame::empty();N];
        for (i, f) in frame_data.iter().enumerate() {
            frames[i] = AsciiFrame::new(f.1, f.2, f.0);
        }

        Self { 
            frames, 
            current_frame_index: start,
            max_frame_index: end,
            animation_frame_timer: 0
        } 
    
    }

    pub fn empty() -> Self {
        Self {
            frames: [AsciiFrame::empty();N],
            current_frame_index: 0,
            max_frame_index: 1,
            animation_frame_timer: 1
        }
    }

}


/* ========================================================================= * 
 * -------------------------- IMAGE ANIMATION TOOLS ------------------------ *
 * ========================================================================= */ 
#[derive(Clone, Copy)]
struct ImageFrame {
    n_frames_active: u32,
    image_path: &'static str
}

impl ImageFrame {
    
    fn new(n_frames_active: u32, image_path: &'static str) -> Self {
        Self { n_frames_active, image_path }
    }

    fn empty() -> Self {
        Self { n_frames_active: 0, image_path: "" }
    }

}

impl FrameData for ImageFrame {
    fn get_max_active_frames(&self) -> u32 {
        self.n_frames_active
    }
}

/// **NOT YET IMPLEMENTED** 
/// # Image Based Animation Struct
/// Loads a series of sprite based frames into an object that can keep track 
/// of it's own animation state and update itself when events are triggered.
pub type SpriteAnimation<const N: usize> = Animator<N, ImageFrame>;

impl<const N: usize> Animator<N, ImageFrame> {
    
    pub fn new(
        // (frames_active: u32, image_path: &'static str)
        frame_data: [(u32, &'static str);N], 
        start: usize, 
        end: usize
    ) -> Self {
        
        let mut frames: [ImageFrame;N] = [ImageFrame::empty();N];
        
        for (i, f) in frame_data.iter().enumerate() {
            frames[i] = ImageFrame::new(f.0, f.1);
        }

        Self { 
            frames, 
            current_frame_index: start,
            max_frame_index: end,
            animation_frame_timer: 0
        } 
    
    }

    pub fn empty() -> Self {
        Self {
            frames: [ImageFrame::empty();N],
            current_frame_index: 0,
            max_frame_index: 1,
            animation_frame_timer: 1
        }
    }

}


pub fn animation_preview<const N: usize>(
    ascii_art: &AsciiAnimation<N>, 
    loop_n_times: usize 
) {

    let ansi_strings: Vec<(u64, String)> = ascii_art
        .frames 
        .iter()
        .map(|x| (
                (x.get_max_active_frames() as u64) * 16667, 
                x.to_ansi_color_string()
            )
        )
        .collect();

    let mut loop_counter: usize = 0;

    if ansi_strings.len() > 0 {
        
        let mut count: usize = 0;
        let clear_seq: &'static str = "\x1b[2J\x1b[3J\x1b[H"; 
        
        loop {

            match ansi_strings.get(count) {
                Some(f) => {
                   
                    let loop_ct_msg: String = match loop_n_times > 0 {
                        true => format!("{}", loop_n_times - loop_counter),
                        false => String::from("infinite")
                    };
                    print!(
                        "{}\x1b[1;32mLOOPS TO GO: \x1b[0m{}\n{}", 
                        clear_seq, 
                        loop_ct_msg, 
                        f.1);
                    
                    if count + 1 < ansi_strings.len() { 
                        count += 1;
                    }
                    else {
                        count = 0;
                        if loop_n_times > 0 {
                            loop_counter += 1;
                            if loop_counter == loop_n_times + 1 {
                                break;
                            }
                        }
                    }

                    sleep(Duration::from_micros(f.0));

                },
                None => {
                    break;
                }
            }
         
        }
    
    }

}


