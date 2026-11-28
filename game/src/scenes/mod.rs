use crate::state_mgmt::game_state::GameState;
use crate::game_objects::drawable::Drawable;
use engine::rendering::start_new_scene;


pub enum GameMode {
    MainMenu,
    GamePlay
}


pub fn draw_scene(game_state: &mut GameState) { 

    // Instead of creating a smart point to objects with the "drawable" trait,
    // we should probably create a new enum for game objects that can hold 
    // different types, then create a vector of enums.
    let mut game_objs: Vec<Box<dyn Drawable>> = Vec::new();

    match game_state.mode {

        GameMode::MainMenu => {
            
            // draw_thread.draw_text(game_state.meta.title, 12, 12, 20, Color::WHITE);
        
        },
        
        GameMode::GamePlay => {}

    };

    // Start drawing a new scene. This function call only clears the background
    // and starts a new frame. More logic is needed to actually draw the scene.
    start_new_scene(&mut game_state.engine);

    // Start drawing objects here

}


