#![allow(dead_code)]

//! Helpers shared by the tests.

use l9_launderette::{Load, Programme};
use std::time::Duration;

/// A load for the ticket, programme and weight given.
pub fn load(ticket: u32, programme: Programme, kilos: u32) -> Load {
    Load {
        ticket,
        programme,
        kilos,
    }
}

pub fn minutes(n: u64) -> Duration {
    Duration::from_secs(n * 60)
}
