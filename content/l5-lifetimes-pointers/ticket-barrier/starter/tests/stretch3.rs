use std::mem::size_of;

use l5_ticket_barrier::gate::{Barrier, Closed, Open};
use l5_ticket_barrier::Ticket;

// A `match` with no arms only compiles on a type that has no values. If a
// state is still a unit struct, these are E0004: there's a value, and the
// match doesn't cover it.
fn never_closed(state: Closed) -> u32 {
    match state {}
}

fn never_open(state: Open) -> u32 {
    match state {}
}

#[test]
fn the_states_have_no_values() {
    // Only compiling matters: there's no value to call these with.
    let closed: fn(Closed) -> u32 = never_closed;
    let open: fn(Open) -> u32 = never_open;
    let _ = (closed, open);
}

#[test]
fn the_states_take_no_space() {
    assert_eq!(size_of::<Closed>(), 0);
    assert_eq!(size_of::<Open>(), 0);
}

#[test]
fn a_barrier_is_the_size_of_its_log_in_either_state() {
    assert_eq!(size_of::<Barrier<Closed>>(), size_of::<Vec<String>>());
    assert_eq!(size_of::<Barrier<Open>>(), size_of::<Vec<String>>());
}

#[test]
fn a_barrier_still_opens_and_closes() {
    let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
    let closed = Barrier::new().open(&ticket).close();
    assert_eq!(closed.log(), ["open for 1042", "closed"]);
}
