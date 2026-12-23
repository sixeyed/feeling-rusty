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

/// The price band a row is sold in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    /// The front third of the rows.
    Front,
    /// The rows between the front and the back.
    Middle,
    /// The back third of the rows.
    Back,
}

impl Band {
    /// The price of a seat in this band, in pence.
    pub const fn price(self) -> u32 {
        match self {
            Band::Front => 3200,
            Band::Middle => 2400,
            Band::Back => 1600,
        }
    }
}

/// A venue's seating plan: `ROWS` rows of `SEATS` seats each. Most venues
/// on the tour have rows of twelve, so `SEATS` is 12 unless you say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan<const ROWS: usize, const SEATS: usize = 12> {
    seats: [[Seat; SEATS]; ROWS],
}

impl<const ROWS: usize, const SEATS: usize> Plan<ROWS, SEATS> {
    /// A plan with every seat free, numbered from 1 in each row.
    pub const fn new() -> Self {
        let mut seats = [[Seat {
            number: 0,
            booked: false,
        }; SEATS]; ROWS];
        let mut row = 0;
        while row < ROWS {
            let mut seat = 0;
            while seat < SEATS {
                seats[row][seat].number = seat + 1;
                seat += 1;
            }
            row += 1;
        }
        Plan { seats }
    }

    /// Every seat, row by row from the front.
    pub fn grid(&self) -> &[[Seat; SEATS]; ROWS] {
        &self.seats
    }

    /// The seat with this number in this row, both counting from 1, or
    /// `None` if the plan has no such seat.
    pub fn seat(&self, row: usize, number: usize) -> Option<Seat> {
        let row = self.seats.get(row.checked_sub(1)?)?;
        row.get(number.checked_sub(1)?).copied()
    }

    /// Books a free seat.
    ///
    /// # Errors
    ///
    /// [`BookingError::NoSuchSeat`] if the plan has no such seat, and
    /// [`BookingError::AlreadyBooked`] if it's been sold already.
    pub fn book(&mut self, row: usize, number: usize) -> Result<(), BookingError> {
        let seat = row
            .checked_sub(1)
            .and_then(|row| self.seats.get_mut(row))
            .and_then(|seats| seats.get_mut(number.checked_sub(1)?))
            .ok_or(BookingError::NoSuchSeat)?;
        if seat.booked {
            return Err(BookingError::AlreadyBooked);
        }
        seat.booked = true;
        Ok(())
    }

    /// How many seats are still free.
    pub fn free_seats(&self) -> usize {
        self.seats.iter().map(|row| row.free_seats()).sum()
    }

    /// Books every seat that is booked in `other`, a plan of the same venue.
    pub fn merge(&mut self, other: &Plan<ROWS, SEATS>) {
        for (mine, theirs) in self.seats.iter_mut().zip(&other.seats) {
            for (seat, sold) in mine.iter_mut().zip(theirs) {
                seat.booked |= sold.booked;
            }
        }
    }

    /// How many seats the plan has.
    pub const fn capacity() -> usize {
        ROWS * SEATS
    }

    /// The band a row is sold in, counting rows from 1 at the front: the
    /// front third of the rows (rounded down) are [`Band::Front`], the same
    /// number at the back are [`Band::Back`], and the rest are
    /// [`Band::Middle`].
    pub const fn band(row: usize) -> Band {
        let third = ROWS / 3;
        if row <= third {
            Band::Front
        } else if row > ROWS - third {
            Band::Back
        } else {
            Band::Middle
        }
    }

    /// How many seats are sold in `band`.
    pub const fn seats_in_band(band: Band) -> usize {
        let third = ROWS / 3;
        let rows = match band {
            Band::Front | Band::Back => third,
            Band::Middle => ROWS - 2 * third,
        };
        rows * SEATS
    }

    /// What the plan takes, in pence, when every seat is sold.
    pub const fn full_house() -> u32 {
        let mut pence = 0;
        let mut row = 1;
        while row <= ROWS {
            pence += Self::band(row).price() * SEATS as u32;
            row += 1;
        }
        pence
    }

    /// Asks `pick` for one seat in each row, front to back, and books it if
    /// it's free. Gives back how many seats it booked.
    pub fn book_with<F>(&mut self, pick: F) -> usize
    where
        F: for<'a> Fn(&'a [Seat; SEATS]) -> &'a Seat,
    {
        let mut booked = 0;
        for row in &mut self.seats {
            let number = pick(row).number;
            if let Some(seat) = number.checked_sub(1).and_then(|i| row.get_mut(i)) {
                if !seat.booked {
                    seat.booked = true;
                    booked += 1;
                }
            }
        }
        booked
    }
}

impl<const ROWS: usize, const SEATS: usize> Default for Plan<ROWS, SEATS> {
    fn default() -> Self {
        Self::new()
    }
}

/// What any row of seats can tell you, whatever its length.
pub trait SeatRow {
    /// How many seats in the row are free.
    fn free_seats(&self) -> usize;

    /// The number of the first seat in the leftmost run of `K` free seats
    /// side by side, or `None` if there isn't one. `K` must be at least 1
    /// and no longer than the row, or the code doesn't compile.
    fn find_block<const K: usize>(&self) -> Option<usize>;
}

impl<const N: usize> SeatRow for [Seat; N] {
    fn free_seats(&self) -> usize {
        self.iter().filter(|seat| !seat.booked).count()
    }

    fn find_block<const K: usize>(&self) -> Option<usize> {
        const { assert!(K >= 1 && K <= N, "a block must have 1 to N seats") };
        self.windows(K)
            .position(|block| block.iter().all(|seat| !seat.booked))
            .map(|start| start + 1)
    }
}
