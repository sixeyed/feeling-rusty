//! Egg timer: the moving parts of async Rust, written by hand for the
//! kitchen at Hollins Farm.
//!
//! A [`Countdown`] is a future that is pending a set number of times, an
//! [`EggTimer`] is finished by another thread, [`Timed`] wraps any future and
//! counts its polls, and [`block_on`] runs a future to the end on the
//! current thread, with no runtime crate at all.

#![forbid(unsafe_code)]

mod countdown;
mod egg_timer;
mod executor;
mod timed;

pub use countdown::Countdown;
pub use egg_timer::{EggTimer, Ringer};
pub use executor::{block_on, thread_waker};
pub use timed::{timed, Timed};
