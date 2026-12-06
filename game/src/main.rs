

mod state_mgmt;
mod game_objects; 
mod scenes;
use state_mgmt::*;

// ------------------------------------------------------------------------- //
// For testing
use engine::graphics::colors::{hex_str_to_rgba, parse_hex};

fn test_fn() {

    hex_str_to_rgba("#FF1100"); 
    parse_hex("#FF1100"); 

}
// ------------------------------------------------------------------------- //


// Constant values for game meta data
const GAME_TITLE: &str = "Space Raider";



// ------------------------- Main game loop -------------------------------- //
fn main() {

    // let game = game_state::GameState::new(GAME_TITLE);
    // game.run();
    test_fn();

}


