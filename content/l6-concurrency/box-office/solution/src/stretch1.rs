//! Best available: the box office picks the seat.

use std::sync::{Mutex, PoisonError};

use crate::{SaleError, SeatingPlan, Ticket};

/// Sells `buyer` the best seat still free, and returns its name;
/// `Err(SaleError::SoldOut)` if there's none. Finding the seat and issuing
/// the ticket happen under one lock, so no other window can take the seat in
/// between.
///
/// `between` is called after the seat is found and before the ticket is
/// issued. The tests use it to send a second window to the same seat.
pub fn sell_best_available(
    plan: &Mutex<SeatingPlan>,
    buyer: &str,
    between: impl Fn(),
) -> Result<String, SaleError> {
    let mut seats = plan.lock().unwrap_or_else(PoisonError::into_inner);
    let seat = seats.best_available().ok_or(SaleError::SoldOut)?;
    between();
    seats.issue(Ticket::new(&seat, buyer));
    Ok(seat)
}
