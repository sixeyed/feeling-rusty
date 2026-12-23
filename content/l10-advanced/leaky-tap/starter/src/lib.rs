//! Leaky tap: the library inside the water meter at Ivy Cottage.
//!
//! The meter takes a reading every hour, spots a tap left dripping overnight,
//! and keeps a running total for the bill. It was written to be quick, and
//! every test it came with passes.

#![deny(clippy::undocumented_unsafe_blocks, clippy::missing_safety_doc)]

pub mod day;
pub mod fill;
pub mod history;
pub mod usage;
