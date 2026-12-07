use std::cmp::Reverse;

use l3_print_room::{Job, PrintRoom, Priority, Ranked};

#[test]
fn jobs_of_equal_priority_print_in_the_order_they_arrived() {
    let mut room = PrintRoom::new();
    room.submit(Job::new("Minutes", 3), Priority::Normal);
    room.submit(Job::new("Agenda", 1), Priority::Normal);
    room.submit(Job::new("Zine", 16), Priority::Normal);
    room.submit(Job::new("Budget", 5), Priority::Normal);
    assert_eq!(room.next_job(), Some(Job::new("Minutes", 3)));
    assert_eq!(room.next_job(), Some(Job::new("Agenda", 1)));
    assert_eq!(room.next_job(), Some(Job::new("Zine", 16)));
    assert_eq!(room.next_job(), Some(Job::new("Budget", 5)));
}

#[test]
fn priority_comes_first_and_arrival_settles_ties() {
    let mut room = PrintRoom::new();
    room.submit(Job::new("Expenses", 2), Priority::Normal);
    room.submit(Job::new("Agenda", 1), Priority::Urgent);
    room.submit(Job::new("Rota", 2), Priority::Normal);
    room.submit(Job::new("Poster", 1), Priority::Low);
    room.submit(Job::new("Contract", 9), Priority::Urgent);
    assert_eq!(room.next_job(), Some(Job::new("Agenda", 1)));
    assert_eq!(room.next_job(), Some(Job::new("Contract", 9)));
    assert_eq!(room.next_job(), Some(Job::new("Expenses", 2)));
    assert_eq!(room.next_job(), Some(Job::new("Rota", 2)));
    assert_eq!(room.next_job(), Some(Job::new("Poster", 1)));
}

#[test]
fn arrivals_are_numbered_from_zero() {
    let mut room = PrintRoom::new();
    room.submit(Job::new("Minutes", 3), Priority::Normal);
    room.submit(Job::new("Agenda", 1), Priority::Normal);
    assert_eq!(room.waiting().peek().unwrap().arrival, Reverse(0));
    room.next_job();
    assert_eq!(room.waiting().peek().unwrap().arrival, Reverse(1));
}

#[test]
fn arrival_numbers_are_never_reused_after_a_job_prints() {
    let mut room = PrintRoom::new();
    room.submit(Job::new("Agenda", 1), Priority::Normal);
    room.submit(Job::new("Budget", 5), Priority::Normal);
    assert_eq!(room.next_job(), Some(Job::new("Agenda", 1)));
    room.submit(Job::new("Crossword", 2), Priority::Normal);
    assert_eq!(room.next_job(), Some(Job::new("Budget", 5)));
    assert_eq!(room.next_job(), Some(Job::new("Crossword", 2)));
}

#[test]
fn an_earlier_arrival_outranks_a_later_one_at_the_same_priority() {
    let earlier = Ranked {
        priority: Priority::Normal,
        arrival: Reverse(1),
        job: Job::new("Agenda", 1),
    };
    let later = Ranked {
        priority: Priority::Normal,
        arrival: Reverse(2),
        job: Job::new("Zine", 16),
    };
    assert!(earlier > later);
}
