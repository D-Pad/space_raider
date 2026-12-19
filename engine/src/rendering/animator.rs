use std::marker::Copy;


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
/// let color_map: &'static str = r#"
///  1 
/// 221
///  22
/// "#;
/// let n_frames_active: u32 = 10;
/// ```
/// An the image is the raw ascii text, while the "color map" is the color of 
/// each ASCII character. Colors are hex numbers 0-F. The example image above
/// would result in a 'flower' shape where the stems are green (color 2) and 
/// the flower buds are red (color 1)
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
        
        let mut color_string: String = String::new();
        let lines: Vec<&'static str> = self.image.lines().collect(); 
        let color_map: Vec<&'static str> = self.color_map.lines().collect(); 
        let color_map_length = color_map.len(); 
        let last_color_code: char = ' ';

        for (i, line) in lines.iter().enumerate() {
            
            for (n, ch) in line.chars().enumerate() {
                
                if i < color_map_length {
                    
                    let color_line = match color_map.get(i) {
                        Some(l) => l,
                        None => ""
                    };
                    
                    if n < color_line.len() {
                        if ch != last_color_code {
                            let ansi = format!(
                                "\x1b[38;2;{};{};{}m",
                                0, 200, 255 
                            );
                            color_string.push_str(&ansi);
                        }
                    } 
                
                }
            
            } 
        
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


pub fn animation_preview<const N: usize>(ascii_art: &AsciiAnimation<N>) {

    let ansi_strings: Vec<String> = ascii_art
        .frames 
        .iter()
        .map(|x| x.to_ansi_color_string())
        .collect();

    for frame in ansi_strings {
        println!("{}", frame);
    } 

}


