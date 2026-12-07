//! The enquiries desk: short answers built from `Option` and `Result`.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch3;`.
//! It compiles, but every answer is spelled out with `match`.

use crate::stretch2::{claim, Ticket};
use crate::{Locker, Suitcase};

/// Why the desk couldn't hand a suitcase over.
#[derive(Debug, PartialEq)]
pub enum DeskError {
    /// The code isn't written like `LL-42`.
    BadCode(String),
    /// The code is fine, but no ticket has this number.
    NoSuchTicket(u32),
}

/// The weight of the suitcase in a locker, or `None` if it's empty.
pub fn weight_in(locker: &Locker<Suitcase>) -> Option<u32> {
    match locker.peek() {
        Some(case) => Some(case.weight_kg),
        None => None,
    }
}

/// The day rate for a locker, in pounds: 5 for a suitcase up to 20 kg, 8 for
/// a heavier one, and 2 to keep an empty locker reserved.
pub fn day_rate(locker: &Locker<Suitcase>) -> u32 {
    match weight_in(locker) {
        Some(kg) => match kg > 20 {
            true => 8,
            false => 5,
        },
        None => 2,
    }
}

/// The number in a ticket code like `LL-42`, or `None` if the code isn't
/// `LL-` followed by a whole number.
pub fn ticket_number(code: &str) -> Option<u32> {
    match code.strip_prefix("LL-") {
        Some(digits) => match digits.parse() {
            Ok(number) => Some(number),
            Err(_) => None,
        },
        None => None,
    }
}

/// Hands over the suitcase for a ticket code like `LL-42`, removing its
/// ticket.
pub fn claim_by_code(
    tickets: &mut Vec<Ticket<u32, Suitcase>>,
    code: &str,
) -> Result<Suitcase, DeskError> {
    match ticket_number(code) {
        Some(number) => match claim(tickets, &number) {
            Some(case) => Ok(case),
            None => Err(DeskError::NoSuchTicket(number)),
        },
        None => Err(DeskError::BadCode(code.to_string())),
    }
}
