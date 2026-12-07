//! The enquiries desk: short answers built from `Option` and `Result`.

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
    locker.peek().map(|case| case.weight_kg)
}

/// The day rate for a locker, in pounds: 5 for a suitcase up to 20 kg, 8 for
/// a heavier one, and 2 to keep an empty locker reserved.
pub fn day_rate(locker: &Locker<Suitcase>) -> u32 {
    weight_in(locker)
        .map(|kg| if kg > 20 { 8 } else { 5 })
        .unwrap_or(2)
}

/// The number in a ticket code like `LL-42`, or `None` if the code isn't
/// `LL-` followed by a whole number.
pub fn ticket_number(code: &str) -> Option<u32> {
    code.strip_prefix("LL-")
        .and_then(|digits| digits.parse().ok())
}

/// Hands over the suitcase for a ticket code like `LL-42`, removing its
/// ticket.
pub fn claim_by_code(
    tickets: &mut Vec<Ticket<u32, Suitcase>>,
    code: &str,
) -> Result<Suitcase, DeskError> {
    let number = ticket_number(code).ok_or(DeskError::BadCode(code.to_string()))?;
    claim(tickets, &number).ok_or(DeskError::NoSuchTicket(number))
}
