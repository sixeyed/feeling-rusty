//! The `tide-gauge` program: the real arguments, input, output and
//! environment, passed to the library, which does the work.

use l7_tide_gauge::run_with;
use std::env;
use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    let stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    match run_with(env::args(), stdin, &mut stdout, |name| env::var(name).ok()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tide-gauge: {error}");
            ExitCode::FAILURE
        }
    }
}
