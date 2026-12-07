use std::mem::size_of;

use l5_ticket_barrier::gate::{Barrier, BarrierState, Closed, Open};
use l5_ticket_barrier::Ticket;

/// Works for a barrier in any state, and only for those.
fn sign_of<State: BarrierState>(barrier: &Barrier<State>) -> &'static str {
    barrier.sign()
}

#[test]
fn each_state_has_its_own_sign() {
    assert_eq!(Closed::sign(), "Insert ticket");
    assert_eq!(Open::sign(), "Walk through");
}

#[test]
fn a_barrier_shows_the_sign_for_its_state() {
    let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
    let closed = Barrier::new();
    assert_eq!(sign_of(&closed), "Insert ticket");
    let open = closed.open(&ticket);
    assert_eq!(sign_of(&open), "Walk through");
    assert_eq!(open.close().sign(), "Insert ticket");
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
