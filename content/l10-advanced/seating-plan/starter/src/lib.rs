//! Seating plan: the plans for every venue on the Mayfly Players' tour,
//! with each venue's size written into the type of its plan.
//!
//! A [`Plan`] is a grid of [`Seat`]s, `ROWS` rows of `SEATS` seats, held in
//! an array whose length the compiler knows.

#![forbid(unsafe_code)]

/// One seat in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    /// The number on the seat, counting from 1 at the left of the row.
    pub number: usize,
    /// Whether the seat has been sold.
    pub booked: bool,
}

/// Why a seat couldn't be booked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookingError {
    /// There's no seat with that row and number in this plan.
    NoSuchSeat,
    /// The seat has been sold already.
    AlreadyBooked,
}

/// A venue's seating plan: `ROWS` rows of `SEATS` seats each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan<const ROWS: usize, const SEATS: usize> {
    // Your field goes here: the seats, as a `[[Seat; SEATS]; ROWS]`.
}

impl<const ROWS: usize, const SEATS: usize> Plan<ROWS, SEATS> {
    /// A plan with every seat free, numbered from 1 in each row.
    pub fn new() -> Self {
        todo!("make a plan of {ROWS} rows of {SEATS} free seats")
    }

    /// Every seat, row by row from the front.
    pub fn grid(&self) -> &[[Seat; SEATS]; ROWS] {
        todo!("lend out the seats")
    }

    /// The seat with this number in this row, both counting from 1, or
    /// `None` if the plan has no such seat.
    pub fn seat(&self, row: usize, number: usize) -> Option<Seat> {
        todo!("find seat {number} in row {row}")
    }

    /// Books a free seat.
    ///
    /// # Errors
    ///
    /// [`BookingError::NoSuchSeat`] if the plan has no such seat, and
    /// [`BookingError::AlreadyBooked`] if it's been sold already.
    pub fn book(&mut self, row: usize, number: usize) -> Result<(), BookingError> {
        todo!("book seat {number} in row {row}")
    }

    /// How many seats are still free.
    pub fn free_seats(&self) -> usize {
        todo!("count the free seats")
    }

    /// Books every seat that is booked in `other`, a plan of the same venue.
    pub fn merge(&mut self, other: &Plan<ROWS, SEATS>) {
        todo!("book what {other:?} has booked")
    }
}

impl<const ROWS: usize, const SEATS: usize> Default for Plan<ROWS, SEATS> {
    fn default() -> Self {
        Self::new()
    }
}
