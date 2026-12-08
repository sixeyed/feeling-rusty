use l5_ticket_barrier::gate::{Barrier, Closed, Open};
use l5_ticket_barrier::Ticket;

/// Only a closed barrier can be passed here.
fn let_through(barrier: Barrier<Closed>, ticket: &Ticket) -> Barrier<Closed> {
    let open: Barrier<Open> = barrier.open(ticket);
    open.close()
}

#[test]
fn a_new_barrier_is_closed_with_an_empty_log() {
    let barrier: Barrier<Closed> = Barrier::new();
    assert!(barrier.log().is_empty());
}

#[test]
fn opening_a_closed_barrier_gives_an_open_one() {
    let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
    let open: Barrier<Open> = Barrier::new().open(&ticket);
    assert_eq!(open.log(), ["open for 1042"]);
}

#[test]
fn closing_an_open_barrier_gives_a_closed_one() {
    let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
    let open = Barrier::new().open(&ticket);
    let closed: Barrier<Closed> = open.close();
    assert_eq!(closed.log(), ["open for 1042", "closed"]);
}

#[test]
fn a_closed_barrier_can_be_opened_again() {
    let tickets = [
        Ticket::new(1042, "Hollin Bridge to Marram Sands"),
        Ticket::new(1043, "Hollin Bridge to Wexley"),
        Ticket::new(1044, "Hollin Bridge to Pennock"),
    ];
    let mut barrier = Barrier::new();
    for ticket in &tickets {
        barrier = let_through(barrier, ticket);
    }
    assert_eq!(
        barrier.log(),
        [
            "open for 1042",
            "closed",
            "open for 1043",
            "closed",
            "open for 1044",
            "closed"
        ]
    );
}

#[test]
fn the_log_is_read_the_same_way_in_either_state() {
    fn entries_closed(barrier: &Barrier<Closed>) -> usize {
        barrier.log().len()
    }
    fn entries_open(barrier: &Barrier<Open>) -> usize {
        barrier.log().len()
    }
    let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
    let closed = Barrier::new();
    assert_eq!(entries_closed(&closed), 0);
    let open = closed.open(&ticket);
    assert_eq!(entries_open(&open), 1);
    assert_eq!(entries_closed(&open.close()), 2);
}

#[test]
fn an_open_barrier_has_no_open_and_a_closed_one_has_no_close() {
    // Rust looks for a type's own methods before a trait's. These traits give
    // Barrier<Open> an `open` and Barrier<Closed> a `close` that are only
    // found if the barrier has none of its own. If it does, the calls below
    // get the barrier's own method, which doesn't return a &str, and this
    // test doesn't compile. If you get E0369 here, `open` or `close` exists
    // on a state it shouldn't.
    trait OpenAgain {
        fn open(self, ticket: &Ticket) -> &'static str;
    }
    impl OpenAgain for Barrier<Open> {
        fn open(self, _ticket: &Ticket) -> &'static str {
            "an open barrier can't be opened"
        }
    }
    trait CloseAgain {
        fn close(self) -> &'static str;
    }
    impl CloseAgain for Barrier<Closed> {
        fn close(self) -> &'static str {
            "a closed barrier can't be closed"
        }
    }

    let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
    let open = Barrier::new().open(&ticket);
    assert_eq!(open.open(&ticket), "an open barrier can't be opened");
    let closed = Barrier::new();
    assert_eq!(closed.close(), "a closed barrier can't be closed");
}
