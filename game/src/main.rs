use std::process;

// Custom crates and modules
mod state_mgmt;
mod game_objects; 
mod scenes;
mod benches;
mod ascii_objects;

use state_mgmt::*;


// ------------------------------------------------------------------------- //
// For testing
use engine::{
    rendering::animator::animation_preview,
    interface::*
};


// ------------------------------------------------------------------------- //


// Constant values for game meta data
const GAME_TITLE: &str = "Space Raider";



// ------------------------- Main game loop -------------------------------- //
fn main() {

    // ---- Main game function ---- 
    // This function should start the game, and will be passed as the first 
    // argument into `Interface::new()`
    fn main_game_fn() {
        game_state::GameState::new(GAME_TITLE).run();
    }

    // ---- Development Function ----
    // For testing and debugging the game as it's built
    fn dev_fn() {
    
        use ascii_objects::ships;
        
        let player_ship = ships::PlayerShip::new();
        animation_preview(&player_ship.animator, 20);
    
    }

    // ---- Benchmarks Functions ----
    // Place all benchmark functions in this vector. They will be ran 
    // sequentially when the --bench parameter is passed as a CLI argument.
    let benches: Vec<fn()> = Vec::from([
        benches::run_benchmark as fn()
    ]);

    let mut interface = Interface::new(main_game_fn, dev_fn, benches);
    
    if let Err(error) = interface.start() {
        eprintln!("{}", error.0);
        process::exit(error.1); 
    };

}

