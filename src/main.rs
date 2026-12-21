use std::{env, error::Error};

use cli::errors::InvalidArgumentError;

mod cli;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let result = match args.get(1).map(|s| s.as_str()) {
        Some("setup") => cli::commands::setup(),
        Some("add") => cli::commands::add(),
        _ => {
            eprintln!("slink: invalid argument");
            return Err(Box::new(InvalidArgumentError {}));
        }
    };

    if let Err(e) = result {
        eprintln!("{}", e);
        return Err(Box::new(e));
    }

    Ok(())
}
