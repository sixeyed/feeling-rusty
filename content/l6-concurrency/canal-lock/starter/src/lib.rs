//! Canal lock: boats going up and down through one chamber with a gate at
//! each end.
//!
//! Each gate has a mutex of its own. A boat going through the chamber holds
//! both gates' mutexes for the whole of its passage, so no other boat can use
//! either gate until it has gone through.

use std::sync::Mutex;

/// How high the water in the chamber is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Level with the canal below.
    Low,
    /// Level with the canal above.
    High,
}

/// One of the chamber's gates, and the boats that have gone through it.
#[derive(Debug, Default)]
pub struct Gate {
    passed: Vec<String>,
}

impl Gate {
    /// Records `boat` going through this gate.
    pub fn pass(&mut self, boat: &str) {
        self.passed.push(boat.to_string());
    }

    /// Every boat that has gone through this gate, in the order they went.
    pub fn passed(&self) -> &[String] {
        &self.passed
    }
}

/// The chamber's two gates, each behind a mutex of its own.
#[derive(Debug, Default)]
pub struct Gates {
    /// The gate at the top, onto the canal above.
    pub upper: Mutex<Gate>,
    /// The gate at the bottom, onto the canal below.
    pub lower: Mutex<Gate>,
}

impl Gates {
    /// Two closed gates that no boat has gone through yet.
    pub fn new() -> Gates {
        Gates::default()
    }
}

/// Takes `boat` up through the chamber: in at the lower gate, out at the
/// upper. It holds both gates' mutexes for the whole passage, and calls
/// `between` once, after taking the first and before taking the second.
pub fn go_up(gates: &Gates, boat: &str, between: impl Fn()) {
    // A boat going up starts at the bottom, so it takes the gate nearest to
    // it first: the lower one.
    let mut lower = gates.lower.lock().unwrap();
    between();
    let mut upper = gates.upper.lock().unwrap();
    lower.pass(boat);
    upper.pass(boat);
}

/// Takes `boat` down through the chamber: in at the upper gate, out at the
/// lower. It holds both gates' mutexes for the whole passage, and calls
/// `between` once, after taking the first and before taking the second.
pub fn go_down(gates: &Gates, boat: &str, between: impl Fn()) {
    // A boat going down starts at the top, so it takes the gate nearest to
    // it first: the upper one.
    let mut upper = gates.upper.lock().unwrap();
    between();
    let mut lower = gates.lower.lock().unwrap();
    upper.pass(boat);
    lower.pass(boat);
}
