//! Bus tracker: where Fellside Buses' buses are, from the positions they
//! report.
//!
//! Every bus reports a [`Position`] as it passes a stop. A [`Board`] keeps
//! the latest position of each bus, and [`replay`] builds one from a day's
//! positions that have already been collected.

mod board;
mod bus;

pub use board::{replay, Board};
pub use bus::{clock, Position};
