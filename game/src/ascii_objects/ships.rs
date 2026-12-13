use engine::{
    graphics::{
        ascii_art::{
            AsciiArt,
        }
    }
};


pub struct PlayerShip {
    animations: AsciiArt<3>, 
}

impl PlayerShip {

    pub fn new() -> Self {

        let frame_data: [(u32, &'static str, &'static str); 3] = [
            // Idle animations 
            PLAYER_SHIP_IDLE_1, 
            PLAYER_SHIP_IDLE_2, 
            PLAYER_SHIP_IDLE_3
        
            // Other animation frames here
        ];

        Self { animations: AsciiArt::new(frame_data, 0, 2) }

    }

}


pub const PLAYER_SHIP_IDLE_1: (u32, &'static str, &'static str) = (
10,
r#"
        /\        
   |   /::\   |   
  /^\  |::|  /^\  
  | |\/:__:\/| |  
  | |[ /00\ ]| |  
 /|#|[ 0OO0 ]|#|\ 
/===|==\00/==|===\
\u_u/\u/--\u/\u_u/
  !   \\;;//  *!  
      *\;;/    *  
        \/*
"#,
r#"




       4444       
   6   4444   6   
 111 11444411 111 

  1   1B33B1  39  
      31331    B  
        991
"#);


pub const PLAYER_SHIP_IDLE_2: (u32, &'static str, &'static str) = (
10,
r#"
        /\        
   |   /::\   |   
  /^\  |::|  /^\  
  | |\/:__:\/| |  
  |#|[ /00\ ]|#|  
 /| |[ 0OO0 ]| |\ 
/===|==\00/==|===\
\u_u/\u/--\u/\u_u/
  ;    \;;/    !  
  *     ''    *
      *        *
"#,
r#"




   6   4444   6   
       4444       
 111 11444411 111 
                  
  1    9229    9  
  9     11    3
        3      B
"#);

                                                                                    
pub const PLAYER_SHIP_IDLE_3: (u32, &'static str, &'static str) = (
10,
r#"
        /\        
   |   /::\   |   
  /^\  |::|  /^\  
  |#|\/:__:\/|#|  
  | |[ /00\ ]| |  
 /| |[ 0OO0 ]| |\ 
/===|==\00/==|===\
\u_u/\u/--\u/\u_u/
  !    \\//    ;  
          *       
  *           *
"#,
r#"



   6          6
       4444  
       4444
 111 11444411 111
                  
  9    9339    3  
          1       
  9           3
"#);


