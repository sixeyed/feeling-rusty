use l5_ticket_barrier::{Barrier, Ticket};

#[test]
fn insert_puts_the_ticket_in_the_slot_and_logs_it() {
    let mut barrier = Barrier::new();
    let returned = barrier.insert(Ticket::new(1042, "Hollin Bridge to Marram Sands"));
    assert_eq!(returned, None);
    assert_eq!(barrier.ticket().map(|t| t.number), Some(1042));
    assert_eq!(barrier.log(), ["ticket 1042 in"]);
}

#[test]
fn inserting_a_second_ticket_hands_back_the_first_without_copying_it() {
    let mut barrier = Barrier::new();
    barrier.insert(Ticket::new(1039, "Pennock to Hollin Bridge"));
    // Where the first ticket's journey text is on the heap.
    let journey_was_at = barrier.ticket().unwrap().journey.as_ptr();

    let first = barrier.insert(Ticket::new(1042, "Hollin Bridge to Marram Sands"));

    let first = first.unwrap();
    assert_eq!(first.number, 1039);
    // The same text, not a copy of it.
    assert_eq!(first.journey.as_ptr(), journey_was_at);
    assert_eq!(barrier.ticket().map(|t| t.number), Some(1042));
    assert_eq!(barrier.log(), ["ticket 1039 in", "ticket 1042 in"]);
}

#[test]
fn return_ticket_empties_the_slot_and_hands_the_ticket_back() {
    let mut barrier = Barrier::new();
    barrier.insert(Ticket::new(1042, "Hollin Bridge to Marram Sands"));
    let journey_was_at = barrier.ticket().unwrap().journey.as_ptr();

    let ticket = barrier.return_ticket().unwrap();

    assert_eq!(ticket.number, 1042);
    assert_eq!(ticket.journey.as_ptr(), journey_was_at);
    assert!(barrier.ticket().is_none());
    assert_eq!(barrier.log(), ["ticket 1042 in", "ticket 1042 out"]);
}

#[test]
fn return_ticket_with_an_empty_slot_gives_nothing_and_logs_nothing() {
    let mut barrier = Barrier::new();
    assert_eq!(barrier.return_ticket(), None);
    barrier.insert(Ticket::new(1042, "Hollin Bridge to Marram Sands"));
    barrier.return_ticket();
    assert_eq!(barrier.return_ticket(), None);
    assert_eq!(barrier.log(), ["ticket 1042 in", "ticket 1042 out"]);
}

#[test]
fn show_puts_up_a_new_message_and_hands_back_the_old_one() {
    let mut barrier = Barrier::new();
    assert_eq!(barrier.message(), "Insert ticket");
    let message_was_at = barrier.message().as_ptr();

    let old = barrier.show("Seek assistance");

    assert_eq!(old, "Insert ticket");
    // The same String, handed back, not a copy of it.
    assert_eq!(old.as_ptr(), message_was_at);
    assert_eq!(barrier.message(), "Seek assistance");
    assert_eq!(barrier.show("Insert ticket"), "Seek assistance");
}

#[test]
fn collect_log_hands_over_the_log_and_leaves_an_empty_one() {
    let mut barrier = Barrier::new();
    barrier.insert(Ticket::new(1042, "Hollin Bridge to Marram Sands"));
    barrier.return_ticket();
    // Where the log's entries are on the heap.
    let entries_were_at = barrier.log().as_ptr();

    let collected = barrier.collect_log();

    assert_eq!(collected, ["ticket 1042 in", "ticket 1042 out"]);
    // The same Vec, handed over, not a copy of it.
    assert_eq!(collected.as_ptr(), entries_were_at);
    assert!(barrier.log().is_empty());

    barrier.insert(Ticket::new(1043, "Hollin Bridge to Wexley"));
    assert_eq!(barrier.log(), ["ticket 1043 in"]);
    assert_eq!(collected.len(), 2);
}

#[test]
fn swap_logs_exchanges_the_logs_of_two_barriers() {
    let mut west = Barrier::new();
    let mut east = Barrier::new();
    west.insert(Ticket::new(1042, "Hollin Bridge to Marram Sands"));
    east.insert(Ticket::new(2001, "Hollin Bridge to Pennock"));
    east.return_ticket();
    let west_entries_were_at = west.log().as_ptr();
    let east_entries_were_at = east.log().as_ptr();

    west.swap_logs(&mut east);

    assert_eq!(west.log(), ["ticket 2001 in", "ticket 2001 out"]);
    assert_eq!(east.log(), ["ticket 1042 in"]);
    assert_eq!(west.log().as_ptr(), east_entries_were_at);
    assert_eq!(east.log().as_ptr(), west_entries_were_at);
    // Only the logs change places: the tickets stay where they were.
    assert_eq!(west.ticket().map(|t| t.number), Some(1042));
    assert!(east.ticket().is_none());
}
