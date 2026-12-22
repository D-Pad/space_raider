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
    benches as engine_bench,
    rendering::animator::animation_preview,
    interface::*
};

fn dev_fn() {

    use ascii_objects::ships;
    
    let player_ship = ships::PlayerShip::new();
    animation_preview(&player_ship.animator, 20);

}
// ------------------------------------------------------------------------- //


// Constant values for game meta data
const GAME_TITLE: &str = "Space Raider";



// ------------------------- Main game loop -------------------------------- //
fn main() {

    // Parse command line arguments
    let args = match Args::new() {
        Ok(cli_args) => cli_args,
        Err(_) => process::exit(1)
    };
    
    match args.arg_type {
        
        ArgType::Run => {
            let game = game_state::GameState::new(GAME_TITLE);
            game.run(); 
        },
        
        ArgType::Dev => dev_fn(),

        ArgType::Bench => {
            
            // Engine benchmarks
            engine_bench::run_benchmark();
            
            // Game benchmarks
            benches::run_benchmark();
        
        }
    
    } 

}

