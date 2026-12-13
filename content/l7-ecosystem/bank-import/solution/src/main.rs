//! The `bank-import` program: the real arguments and output, passed to the
//! library, and an exit code that says what kind of thing went wrong.

use l7_bank_import::program::{exit_code, run};
use std::env;
use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut stdout = io::stdout().lock();
    match run(env::args(), &mut stdout) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("bank-import: {err:#}");
            ExitCode::from(exit_code(&err))
        }
    }
}
