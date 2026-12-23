//! Egg timer: the moving parts of async Rust, written by hand for the
//! kitchen at Hollins Farm.
//!
//! A [`Countdown`] is a future that is pending a set number of times before
//! it's ready. Each stage adds another part, in a module of its own.

#![forbid(unsafe_code)]

mod countdown;

pub use countdown::Countdown;
