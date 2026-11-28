

use crate::game_objects::drawable::Drawable;


struct Ship {
    x_pos: u32,
    y_pos: u32,
    health: u8,
}

impl Ship {

    pub fn new(x_pos: u32, y_pos: u32) -> Self {
       
        let health: u8 = u8::MAX;
        Self { x_pos, y_pos, health }

    }

}


