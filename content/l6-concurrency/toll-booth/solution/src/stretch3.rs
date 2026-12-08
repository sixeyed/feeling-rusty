//! Stretch 3: every lane keeps its own tally of the cars it lets through.
//!
//! A lane is a thread, and each thread's tally is its own: no other thread
//! can see it, so there's nothing to share and nothing to lock.

use std::cell::Cell;

thread_local! {
    static TALLY: Cell<u32> = const { Cell::new(0) };
}

/// Adds one car to this thread's tally.
pub fn count_car() {
    TALLY.set(TALLY.get() + 1);
}

/// The cars this thread has counted since it started, or since it last
/// closed its lane.
pub fn cars_this_lane() -> u32 {
    TALLY.get()
}

/// Closes this thread's lane: returns its tally and starts it again at 0.
pub fn close_lane() -> u32 {
    TALLY.take()
}
