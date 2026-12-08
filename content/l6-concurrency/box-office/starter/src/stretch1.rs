//! Best available: the box office picks the seat.

use std::sync::Mutex;

use crate::{SaleError, SeatingPlan, Ticket};

/// Sells `buyer` the best seat still free, and returns its name;
/// `Err(SaleError::SoldOut)` if there's none.
///
/// `between` is called after the seat is found and before the ticket is
/// issued. The tests use it to send a second window to the same seat.
pub fn sell_best_available(
    plan: &Mutex<SeatingPlan>,
    buyer: &str,
    between: impl Fn(),
) -> Result<String, SaleError> {
    // Hold the lock for as short a time as we can: find the seat, let go of
    // the plan, then come back for it to issue the ticket.
    let seat = plan
        .lock()
        .unwrap()
        .best_available()
        .ok_or(SaleError::SoldOut)?;
    between();
    plan.lock().unwrap().issue(Ticket::new(&seat, buyer));
    Ok(seat)
}
