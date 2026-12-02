//! The `inventory` binary: a thin shell around the library.

use inventory::{cli, store};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let outcome = cli::parse_invocation(&args).and_then(|invocation| {
        let file = store::resolve_path(invocation.file, env::var_os(store::FILE_ENV_VAR));
        cli::run(invocation.command, &file)
    });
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
