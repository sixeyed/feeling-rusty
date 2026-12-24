//! The `hourline` command. Everything it does is in the library's `run`;
//! this only connects it to the real command line, terminal, clock and
//! environment.

use std::io;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use hourline_cli::{run, Io};
use hourline_core::Date;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: today(),
        env: &|name| std::env::var(name).ok(),
    };
    match run(&args, &mut io) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("hourline: {error}");
            ExitCode::from(error.exit_code())
        }
    }
}

/// Today's date, by the clock in UTC. Near midnight that can be a day out
/// from the local date, which only matters to `--this-week` and friends.
fn today() -> Date {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or_default();
    Date::from_days_since_epoch(days).expect("the clock is between the years 1 and 9999")
}
