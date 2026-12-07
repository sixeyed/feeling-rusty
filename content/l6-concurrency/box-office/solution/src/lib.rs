//! Box office: one show's seating plan, sold from several windows at once.
//!
//! Every window runs on a thread of its own, and every window sells from the
//! same plan, kept behind one `Arc<Mutex<_>>`.

use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

pub mod stretch1;
pub mod stretch3;

/// A ticket for one seat, made out to one buyer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub seat: String,
    pub buyer: String,
}

impl Ticket {
    /// A ticket for `seat`, made out to `buyer`.
    pub fn new(seat: &str, buyer: &str) -> Ticket {
        Ticket {
            seat: seat.to_string(),
            buyer: buyer.to_string(),
        }
    }
}

/// Why a window couldn't sell a ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaleError {
    /// There's no seat with that name in the theatre.
    NoSuchSeat,
    /// Someone already has a ticket for that seat.
    AlreadySold,
    /// Every seat has a ticket.
    SoldOut,
}

/// The seats for one show, and the tickets issued for them.
#[derive(Debug, Clone)]
pub struct SeatingPlan {
    seats: Vec<String>,
    tickets: Vec<Ticket>,
}

impl SeatingPlan {
    /// A plan with `seats`, in the order the box office offers them, and no
    /// tickets issued.
    pub fn new(seats: &[&str]) -> SeatingPlan {
        SeatingPlan {
            seats: seats.iter().map(|seat| seat.to_string()).collect(),
            tickets: Vec::new(),
        }
    }

    /// Whether the theatre has a seat called `seat`.
    pub fn has_seat(&self, seat: &str) -> bool {
        self.seats.iter().any(|s| s == seat)
    }

    /// Whether `seat` is in the theatre and nobody has a ticket for it.
    pub fn is_free(&self, seat: &str) -> bool {
        self.has_seat(seat) && !self.tickets.iter().any(|ticket| ticket.seat == seat)
    }

    /// The first free seat, in the order the plan was given; `None` if every
    /// seat has a ticket.
    pub fn best_available(&self) -> Option<String> {
        self.seats.iter().find(|seat| self.is_free(seat)).cloned()
    }

    /// How many seats have no ticket yet.
    pub fn seats_left(&self) -> usize {
        self.seats.iter().filter(|seat| self.is_free(seat)).count()
    }

    /// Records `ticket`. It checks nothing: making sure the seat is free is
    /// the box office's job.
    pub fn issue(&mut self, ticket: Ticket) {
        self.tickets.push(ticket);
    }

    /// Every ticket issued, in the order they were issued.
    pub fn tickets(&self) -> &[Ticket] {
        &self.tickets
    }
}

/// Sells `ticket` at a window: issues it if its seat is in the theatre and
/// free, all under one lock, so no other window can sell the seat in between.
pub fn sell(plan: &Mutex<SeatingPlan>, ticket: Ticket) -> Result<(), SaleError> {
    // Every SeatingPlan method leaves the plan whole even if it panics, so a
    // window that panicked while holding the lock can't have left it
    // half-changed: carry on with it.
    let mut seats = plan.lock().unwrap_or_else(PoisonError::into_inner);
    if !seats.has_seat(&ticket.seat) {
        return Err(SaleError::NoSuchSeat);
    }
    if !seats.is_free(&ticket.seat) {
        return Err(SaleError::AlreadySold);
    }
    seats.issue(ticket);
    Ok(())
}

/// Opens one window for each queue in `windows`. Each window sells its
/// queue's tickets in order, on a thread of its own, from the one shared
/// `plan`. Returns each window's results, in window order.
pub fn serve(
    plan: &Arc<Mutex<SeatingPlan>>,
    windows: Vec<Vec<Ticket>>,
) -> Vec<Vec<Result<(), SaleError>>> {
    let handles: Vec<JoinHandle<Vec<Result<(), SaleError>>>> = windows
        .into_iter()
        .map(|queue| {
            let plan = Arc::clone(plan);
            thread::spawn(move || {
                queue
                    .into_iter()
                    .map(|ticket| sell(&plan, ticket))
                    .collect()
            })
        })
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().expect("a window's thread panicked"))
        .collect()
}
