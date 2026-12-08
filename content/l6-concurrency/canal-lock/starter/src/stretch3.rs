//! A convoy: boats that set off together, once every one of them is ready.

use std::sync::{Barrier, Mutex};
use std::thread;

/// Something that happened in a convoy, with the boat it happened to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The boat is ready to go.
    Ready(String),
    /// The boat sounded its horn to tell the keeper the convoy is coming.
    Horn(String),
    /// The boat set off.
    SetOff(String),
}

/// Sends `boats` off as a convoy, each on a thread of its own, and returns
/// when they've all set off. Each boat logs `Ready` and then waits until
/// every boat in the convoy is ready. Then exactly one of them sounds its
/// horn, and every boat logs `SetOff`.
pub fn convoy(boats: &[&str], log: &Mutex<Vec<Event>>) {
    thread::scope(|s| {
        for &boat in boats {
            s.spawn(move || {
                // Every boat in the convoy waits here until they're all ready.
                let all_ready = Barrier::new(boats.len());
                log.lock().unwrap().push(Event::Ready(boat.to_string()));
                if all_ready.wait().is_leader() {
                    log.lock().unwrap().push(Event::Horn(boat.to_string()));
                }
                log.lock().unwrap().push(Event::SetOff(boat.to_string()));
            });
        }
    });
}
