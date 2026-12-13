//! The `bank-import` program's own code. It lives in the library only so the
//! tests can call it: `src/main.rs` passes it the real arguments and output.
//! Its errors are for a person to read, so it uses `anyhow`.

use crate::{import, ImportError, Statement};
use anyhow::{bail, ensure, Context};
use std::fs::File;
use std::io::{self, BufReader, Write};

/// Imports each statement file named in `args`, after the program's own
/// name, and writes a line about each one to `stdout`. Every statement must
/// be for the same account. Nothing is written unless they all import.
pub fn run(args: impl Iterator<Item = String>, stdout: &mut impl Write) -> anyhow::Result<()> {
    let paths: Vec<String> = args.skip(1).collect();
    if paths.is_empty() {
        bail!("usage: bank-import <statement file>...");
    }

    let mut statements: Vec<(&str, Statement)> = Vec::new();
    for path in &paths {
        let file = File::open(path).with_context(|| format!("opening {path}"))?;
        let statement =
            import(BufReader::new(file)).with_context(|| format!("importing {path}"))?;
        if let Some((_, first)) = statements.first() {
            ensure!(
                statement.account == first.account,
                "{path} is for account {}, not {}",
                statement.account,
                first.account
            );
        }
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
        .context("writing the summary")?;
    }
    stdout.flush().context("writing the summary")
}

/// The exit code for an error from [`run`]: 2 for a statement that isn't in
/// the bank's format, 3 for anything that went wrong reading or writing,
/// and 1 for anything else.
pub fn exit_code(err: &anyhow::Error) -> u8 {
    match err.downcast_ref::<ImportError>() {
        Some(ImportError::Io(_)) => 3,
        Some(_) => 2,
        None if err.is::<io::Error>() => 3,
        None => 1,
    }
}

/// Writes an amount in pence as pounds, such as `£2150.00`.
fn format_pence(pence: i64) -> String {
    format!("£{}.{:02}", pence / 100, pence % 100)
}
