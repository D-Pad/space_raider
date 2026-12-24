use engine::{
    rendering::{
        animator::{
            AsciiAnimation,
            RawAsciiFrame 
        },
        text::GameText
    }
};


pub struct PlayerShip {
    pub animator: AsciiAnimation<3>,
    pub ascii_text: GameText 
}

impl PlayerShip {

    pub fn new() -> Self {

        let frame_data: [RawAsciiFrame; 3] = [
            // Idle animations 
            PLAYER_SHIP_IDLE_1, 
            PLAYER_SHIP_IDLE_2, 
            PLAYER_SHIP_IDLE_3
        
            // Other animation frames here
        ];

        Self { 
            animator: AsciiAnimation::new(frame_data, 0, 2),
            ascii_text: GameText::default()
        }

    }

}

pub const PLAYER_SHIP_IDLE_1: RawAsciiFrame = (
7,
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
r#"5

   6    33    6
  262   33   262
  2 2  3  3  2 2
  2 2  4444  2 2
  262  4444  262
 1112114444112111

  1   1B33B1  39
      31331    B
        991
"#);


pub const PLAYER_SHIP_IDLE_2: RawAsciiFrame = (
7,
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
r#"5

   6    33    6
  262   33   262
  2 2  3  3  2 2
  262  4444  262
  2 2  4444  2 2
 1112114444112111

  1    9339    9
  9     11    3
      3        B
"#);

                                                                                    
pub const PLAYER_SHIP_IDLE_3: RawAsciiFrame = (
7,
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
r#"5

   6    33    6
  262   33   262
  262  3  3  262
  2 2  4444  2 2
  2 2  4444  2 2
 1112114444112111

  9    9339    3
          1
  9           3
"#);


