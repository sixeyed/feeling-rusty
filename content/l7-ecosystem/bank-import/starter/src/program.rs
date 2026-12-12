//! The `bank-import` program's own code. It lives in the library only so the
//! tests can call it: `src/main.rs` passes it the real arguments and output.

use crate::{import, Statement};
use std::fs::File;
use std::io::{BufReader, Write};

/// Imports each statement file named in `args`, after the program's own
/// name, and writes a line about each one to `stdout`. Nothing is written
/// unless they all import.
pub fn run(args: impl Iterator<Item = String>, stdout: &mut impl Write) -> Result<(), String> {
    let mut statements: Vec<(String, Statement)> = Vec::new();
    for path in args.skip(1) {
        let file = File::open(&path).map_err(|e| format!("opening {path}: {e}"))?;
        let statement =
            import(BufReader::new(file)).map_err(|e| format!("importing {path}: {e}"))?;
        statements.push((path, statement));
    }

    for (path, statement) in &statements {
        writeln!(
            stdout,
            "{path}: account {}, {} transactions, in {}, out {}",
            statement.account,
            statement.transactions.len(),
            format_pence(statement.money_in()),
            format_pence(statement.money_out()),
        )
        .map_err(|e| format!("writing the summary: {e}"))?;
    }
    stdout
        .flush()
        .map_err(|e| format!("writing the summary: {e}"))
}

/// Writes an amount in pence as pounds, such as `£2150.00`.
fn format_pence(pence: i64) -> String {
    format!("£{}.{:02}", pence / 100, pence % 100)
}
