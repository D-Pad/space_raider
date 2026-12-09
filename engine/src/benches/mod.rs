use std::time::{Instant, Duration};

use crate::graphics::{
    colors::{
        hex_str_to_rgba,
    }
};


fn hex_str_bench() -> Result<(), &'static str> {
    
    const TEST_STRINGS: [&'static str; 8] = [
        "#FF1100",
        "#77DD22CC",
        "#39A",
        "#B8C4",
        "9944DD",
        "33AA99FF",
        "C91",
        "D89F"
    ];

    let start = Instant::now();
    for _ in 0..0xFFFF {
        for s in TEST_STRINGS {
            if let Err(_) = hex_str_to_rgba(s) {
                return Err("Benchmark failed prematurely on first test")
            }
        }
    }
    let end = start.elapsed();
    
    println!("HEX string to color bench result: {end:?}"); 

    Ok(())

}


pub fn run_benchmark() {
   
    hex_str_bench(); 

}



