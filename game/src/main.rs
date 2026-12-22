use std::process;

// Custom crates and modules
mod state_mgmt;
mod game_objects; 
mod scenes;
mod benches;
mod ascii_objects;

use state_mgmt::*;
use engine::{
    interface::*
};


// Constant values for game meta data
const GAME_TITLE: &'static str = "Space Raider";


// ---- Main game function ---- 
// This function should start the game, and will be passed as the first 
// argument into `Interface::new()`
fn main_entry_point() {
    game_state::GameState::new(GAME_TITLE).run();
}

// ---- Development Function ----
// For testing and debugging the game as it's built
fn development() {

    use ascii_objects::ships;
    use engine::rendering::animator::animation_preview;

    let player_ship = ships::PlayerShip::new();
    animation_preview(&player_ship.animator, 20);

}

// ---- Benchmarks Functions ----
// Place all benchmark functions in this vector. They will be ran 
// sequentially when the --bench parameter is passed as a CLI argument.
const BENCHMARKS: [fn();1] = [
    benches::run_benchmark as fn()
];



// ------------------------- Main game loop -------------------------------- //
fn main() {


    let benches: Vec<fn()> = Vec::from(BENCHMARKS);

    // ---- Initialize the interface ----
    // Create the interface and start the engine.
    let mut interface = Interface::new(main_entry_point, development, benches);
    
    if let Err(error) = interface.start() {
        eprintln!("{}", error.0);
        process::exit(error.1); 
    };

}

