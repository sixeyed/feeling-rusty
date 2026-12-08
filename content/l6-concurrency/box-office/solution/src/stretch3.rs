//! A box office that many windows can read at once.

use std::sync::{PoisonError, RwLock};

use crate::{SaleError, SeatingPlan, Ticket};

/// A box office whose seating plan any number of windows can look at
/// together, while a sale has it to itself.
#[derive(Debug)]
pub struct BoxOffice {
    plan: RwLock<SeatingPlan>,
}

impl BoxOffice {
    /// A box office selling from `plan`.
    pub fn new(plan: SeatingPlan) -> BoxOffice {
        BoxOffice {
            plan: RwLock::new(plan),
        }
    }

    /// Runs `look` on the seating plan and returns what it returns. Any
    /// number of windows can be looking at once; a sale waits until they've
    /// all finished.
    pub fn with_plan<R>(&self, look: impl FnOnce(&SeatingPlan) -> R) -> R {
        let plan = self.plan.read().unwrap_or_else(PoisonError::into_inner);
        look(&plan)
    }

    /// Whether `seat` is in the theatre and free.
    pub fn is_free(&self, seat: &str) -> bool {
        self.with_plan(|plan| plan.is_free(seat))
    }

    /// How many seats have no ticket yet.
    pub fn seats_left(&self) -> usize {
        self.with_plan(|plan| plan.seats_left())
    }

    /// Sells `ticket` if its seat is in the theatre and free. While it runs,
    /// nobody else can look at the plan or sell from it.
    pub fn sell(&self, ticket: Ticket) -> Result<(), SaleError> {
        let mut plan = self.plan.write().unwrap_or_else(PoisonError::into_inner);
        if !plan.has_seat(&ticket.seat) {
            return Err(SaleError::NoSuchSeat);
        }
        if !plan.is_free(&ticket.seat) {
            return Err(SaleError::AlreadySold);
        }
        plan.issue(ticket);
        Ok(())
    }
}
