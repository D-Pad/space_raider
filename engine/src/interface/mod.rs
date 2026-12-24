use std::env::args;


enum ArgParseError {
    TooManyFlags
}

enum ArgType {
    Run,
    Dev,
    Bench,
}

struct Args {
    arg_type: ArgType,
    opts: Vec<String>
}

impl Args {

    pub fn new() -> Result<Self, ArgParseError> {

        let argv: Vec<String> = args().skip(1).collect();
        let mut main_arg: String = String::new();
        let mut main_arg_found: bool = false;
        let mut opts: Vec<String> = Vec::new();

        for arg in argv {
            if arg.starts_with("-") {
                if !main_arg_found {
                    main_arg_found = true;
                    main_arg = arg;
                }
                else {
                    return Err(ArgParseError::TooManyFlags);
                }
            }
            else {
                opts.push(arg);
            }
        }

        let arg_type = match main_arg.as_str() {
            "--bench" | "-b" => ArgType::Bench,
            "--dev" | "-d" => ArgType::Dev,
            _ => ArgType::Run
        };

        Ok(Self { arg_type, opts })

    }

}


fn void_fn() {}


pub struct CliInterface {
    main: fn(),
    dev: fn(),
    benchmarks: Vec<fn()> 
}

impl CliInterface {
    
    pub fn default() -> Self {
        Self { 
            main: void_fn,
            dev: void_fn,
            benchmarks: Vec::new(),
        }
    } 

    pub fn new(main: fn(), dev: fn(), benchmarks: Vec<fn()>) -> Self {
        Self {
            main, 
            dev,
            benchmarks
        } 
    }

    pub fn parse_commands(&mut self) -> Result<(), (&'static str, i32)> {
      
        use crate::benches;

        match Args::new() {
            
            Ok(cli_args) => {
                // Parse command line arguments
                match cli_args.arg_type {

                    ArgType::Run => (self.main)(),

                    ArgType::Dev => (self.dev)(),

                    ArgType::Bench => {
        
                        benches::run_benchmark();

                        for bench in self.benchmarks.iter() {
                            (bench)()
                        }
                    
                    } 

                };

                Ok(())

            },
            Err(e) =>  Err(match e {
                ArgParseError::TooManyFlags => {
                    ("Too many arguments", 1)
                }
            }) 
        }
 
    }

}


