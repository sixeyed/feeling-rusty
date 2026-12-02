//! The `inventory` binary: a thin shell around the library.

use inventory::{cli, store};
use std::env;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let outcome =
        cli::parse(&args).and_then(|command| cli::run(command, Path::new(store::DEFAULT_FILE)));
    match outcome {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
