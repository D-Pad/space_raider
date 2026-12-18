use crate::graphics::ascii_art::AsciiArt;


pub enum DrawableData<const N: usize> {
    Text(String), 
    Ascii(AsciiArt<N>),
    Sprite(&'static str),
    None
}


struct Coordinates {
    x: i32,
    y: i32,
    z: i32
}


pub struct GenericObject<const N: usize> {
    render_type: DrawableData<N>,
    coordinates: Coordinates,
}

impl<const N: usize> GenericObject<N> {
    pub fn default() -> Self {
        Self {
            render_type: DrawableData::None,
            coordinates: Coordinates { x: 0, y: 0, z: 0 }
        }
    }
}

