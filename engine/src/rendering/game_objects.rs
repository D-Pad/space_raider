use crate::rendering::{
    animator::{
        AsciiAnimation
    },
    text::GameText,
};


type Coord = i32;


pub enum DrawableData<const N: usize> {
    Text(GameText), 
    Ascii(AsciiAnimation<N>),
    Sprite(&'static str),
    None
}


// ------------------------ X, Y, and Z Coordinates ------------------------ //
struct Coordinates {
    x: Coord,
    y: Coord,
    z: Coord
}

impl Coordinates {
    
    fn new(x: Coord, y: Coord, z: Coord) -> Self {
        Self { x, y, z }
    }

    fn from_tuple(xyz_coords: (Coord, Coord, Coord)) -> Self {
        let (x, y, z) = xyz_coords;
        Self::new(x, y, z) 
    }

}


// ----------------------------- Hitbox Data ------------------------------- //
struct HitBox {
    width: u32,
    height: u32,
}

impl HitBox {
    
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
    
    fn from_tuple(width_height: (u32, u32)) -> Self {
        let (width, height) = width_height;
        Self::new(width, height)
    }

}


// ----------------------- Generic Game Object Struct ---------------------- //
pub struct GenericObject<const N: usize> {
    render_type: DrawableData<N>,
    coordinates: Coordinates,
    hitbox: HitBox,
}

impl<const N: usize> GenericObject<N> {
   
    pub fn new(
        render_type: DrawableData<N>,
        xyz_coords: (Coord, Coord, Coord),
        hitbox_width_and_height: (u32, u32)) -> Self {
        Self { 
            render_type, 
            coordinates: Coordinates::from_tuple(xyz_coords),
            hitbox: HitBox::from_tuple(hitbox_width_and_height)
        }
    }

    pub fn default() -> Self {
        Self {
            render_type: DrawableData::None,
            coordinates: Coordinates::new(0, 0, 0),
            hitbox: HitBox::new(32, 32)
        }
    }

    /// # Get XYZ Coordinates
    /// Returns the X, Y, and Z coordinates as (x: i32, y: i32, z: i32)
    pub fn get_xyz(&self) -> (Coord, Coord, Coord) {
        (self.coordinates.x, self.coordinates.y, self.coordinates.z)
    }

    /// # Get Hitbox Width and Height
    /// Returns the hitbox width and height as (width: u32, height: u32)
    pub fn get_hitbox(&self) -> (u32, u32) {
        (self.hitbox.width, self.hitbox.height)
    }

}



