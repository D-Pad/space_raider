use std::env::args;


pub enum ArgParseError {
    TooManyFlags
}

pub enum ArgType {
    Run,
    Dev,
    Bench,
}

pub struct Args {
    pub arg_type: ArgType,
    pub opts: Vec<String>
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


