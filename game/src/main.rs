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
    interface::*
};

fn test_fn() {

    use ascii_objects::ships;
    println!("{}", ships::PLAYER_SHIP_IDLE_1.0);
    use engine::graphics::colors::Color;

    for c in Color::DEFAULT_COLOR_ARRAY {
        println!("{}", c.to_rgb());
    }

}
// ------------------------------------------------------------------------- //


// Constant values for game meta data
const GAME_TITLE: &str = "Space Raider";



// ------------------------- Main game loop -------------------------------- //
fn main() {

    let args = match Args::new() {
        Ok(a) => a,
        Err(_) => process::exit(1)
    };
    
    match args.arg_type {
        
        ArgType::Run => {
            let game = game_state::GameState::new(GAME_TITLE);
            game.run(); 
        },
        
        ArgType::Test => test_fn(),

        ArgType::Bench => {
            
            // Engine benchmarks
            engine_bench::run_benchmark();
            
            // Game benchmarks
            benches::run_benchmark();
        
        }
    
    } 

}

