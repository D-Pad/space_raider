use crate::graphics::{
    colors::{
        hex_str_bench 
    }
};



pub fn run_benchmark() {
   
    if let Err(e) = hex_str_bench() {
        println!("{e}"); 
    }; 

}



