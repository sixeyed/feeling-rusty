//! The `bank-import` program: the real arguments and output, passed to the
//! library.

use l7_bank_import::program::run;
use std::env;
use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut stdout = io::stdout().lock();
    match run(env::args(), &mut stdout) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("bank-import: {err}");
            ExitCode::FAILURE
        }
    }
}
