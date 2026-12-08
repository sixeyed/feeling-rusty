//! Stretch 3: every lane keeps a tally of the cars it lets through.
//!
//! A lane is a thread. Every lane's tally is kept in one list for the whole
//! program, behind a lock, and each lane finds its own by its thread's id.

use std::sync::Mutex;
use std::thread::{self, ThreadId};

/// Every lane's tally, by thread.
static TALLIES: Mutex<Vec<(ThreadId, u32)>> = Mutex::new(Vec::new());

/// Adds one car to this thread's tally.
pub fn count_car() {
    let me = thread::current().id();
    let mut tallies = TALLIES.lock().unwrap();
    match tallies.iter_mut().find(|(lane, _)| *lane == me) {
        Some((_, cars)) => *cars += 1,
        None => tallies.push((me, 1)),
    }
}

/// The cars this thread has counted since it started, or since it last
/// closed its lane.
pub fn cars_this_lane() -> u32 {
    let me = thread::current().id();
    let tallies = TALLIES.lock().unwrap();
    tallies
        .iter()
        .find(|(lane, _)| *lane == me)
        .map_or(0, |&(_, cars)| cars)
}

/// Closes this thread's lane: returns its tally and starts it again at 0.
pub fn close_lane() -> u32 {
    let me = thread::current().id();
    let mut tallies = TALLIES.lock().unwrap();
    match tallies.iter().position(|(lane, _)| *lane == me) {
        Some(at) => tallies.remove(at).1,
        None => 0,
    }
}
