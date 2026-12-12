//! Fernhollow Bank's statement importer. A statement is text: an `ACCOUNT`
//! line naming the account, then one transaction to a line, each a date, a
//! payee and an amount in pence.
//!
//! ```text
//! # Fernhollow Bank, current account, December 2026
//! ACCOUNT 40-12-07 31415926
//! 2026-12-01,Corner Shop,-1250
//! 2026-12-03,Salary,215000
//! ```
//!
//! This is the library, used by every program the bank has that reads
//! statements, so its errors are an enum its callers can match on.

use std::io::{self, BufRead};
use std::num::ParseIntError;
use thiserror::Error;

pub mod program;

/// One line of a statement: money in is positive, money out negative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub date: String,
    pub payee: String,
    pub pence: i64,
}

/// A whole statement: the account it is for, such as `40-12-07 31415926`,
/// and its transactions in the order they came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    pub account: String,
    pub transactions: Vec<Transaction>,
}

impl Statement {
    /// The money paid in, in pence.
    pub fn money_in(&self) -> i64 {
        self.transactions
            .iter()
            .map(|transaction| transaction.pence)
            .filter(|&pence| pence > 0)
            .sum()
    }

    /// The money paid out, in pence, as a positive number.
    pub fn money_out(&self) -> i64 {
        -self
            .transactions
            .iter()
            .map(|transaction| transaction.pence)
            .filter(|&pence| pence < 0)
            .sum::<i64>()
    }
}

/// Every way an import can fail.
#[derive(Debug, Error)]
pub enum ImportError {
    /// The reader failed.
    #[error("could not read the statement")]
    Io(#[from] io::Error),

    /// The statement ended, or a transaction came, before an `ACCOUNT` line.
    #[error("the statement has no ACCOUNT line")]
    MissingAccount,

    /// A transaction line that isn't three fields separated by commas.
    #[error("line {line}: expected 3 fields, found {found}")]
    WrongFields { line: usize, found: usize },

    /// An amount that isn't a whole number of pence.
    #[error("line {line}: \"{text}\" is not an amount in pence")]
    BadAmount {
        line: usize,
        text: String,
        #[source]
        cause: ParseIntError,
    },
}

/// Reads a statement. Blank lines and lines starting with `#` are skipped;
/// the first other line must be the `ACCOUNT` line, and every line after it
/// is a transaction. Lines are numbered from 1, counting every line.
pub fn import(input: impl BufRead) -> Result<Statement, ImportError> {
    let mut account = None;
    let mut transactions = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line = line?;
        let text = line.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        if account.is_none() {
            let named = text
                .strip_prefix("ACCOUNT ")
                .ok_or(ImportError::MissingAccount)?;
            account = Some(named.trim().to_string());
        } else {
            transactions.push(parse_transaction(index + 1, text)?);
        }
    }
    let account = account.ok_or(ImportError::MissingAccount)?;
    Ok(Statement {
        account,
        transactions,
    })
}

/// Reads one transaction, `date,payee,amount`, from line number `line`.
fn parse_transaction(line: usize, text: &str) -> Result<Transaction, ImportError> {
    let fields: Vec<&str> = text.split(',').map(str::trim).collect();
    if fields.len() != 3 {
        return Err(ImportError::WrongFields {
            line,
            found: fields.len(),
        });
    }
    let pence = fields[2].parse().map_err(|cause| ImportError::BadAmount {
        line,
        text: fields[2].to_string(),
        cause,
    })?;
    Ok(Transaction {
        date: fields[0].to_string(),
        payee: fields[1].to_string(),
        pence,
    })
}
