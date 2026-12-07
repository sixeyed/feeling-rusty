use l3_print_room::{Job, PrintQueue};

/// Minutes (3 pages), Agenda (1), Annual report (40), Rota (2), in that order.
fn morning_queue() -> PrintQueue {
    let mut queue = PrintQueue::new();
    queue.submit(Job::new("Minutes", 3));
    queue.submit(Job::new("Agenda", 1));
    queue.submit(Job::new("Annual report", 40));
    queue.submit(Job::new("Rota", 2));
    queue
}

#[test]
fn with_enough_paper_every_job_prints_in_order() {
    let mut queue = morning_queue();
    let printed = queue.run(100);
    assert_eq!(printed, vec!["Minutes", "Agenda", "Annual report", "Rota"]);
    assert!(queue.waiting().is_empty());
}

#[test]
fn printing_stops_at_a_job_too_big_for_the_paper_left() {
    let mut queue = morning_queue();
    let printed = queue.run(20);
    assert_eq!(printed, vec!["Minutes", "Agenda"]);
    assert_eq!(
        queue.waiting().front(),
        Some(&Job::new("Annual report", 40))
    );
    assert_eq!(queue.waiting().len(), 2);
}

#[test]
fn a_small_job_behind_the_stuck_one_waits_its_turn() {
    let mut queue = morning_queue();
    queue.run(20);
    assert_eq!(queue.waiting().back(), Some(&Job::new("Rota", 2)));
    assert_eq!(queue.pages_waiting(), 42);
}

#[test]
fn a_job_that_uses_the_last_sheet_still_prints() {
    let mut queue = morning_queue();
    let printed = queue.run(44);
    assert_eq!(printed, vec!["Minutes", "Agenda", "Annual report"]);
    assert_eq!(queue.waiting().front(), Some(&Job::new("Rota", 2)));
}

#[test]
fn an_empty_tray_prints_nothing_and_loses_nothing() {
    let mut queue = morning_queue();
    let printed = queue.run(0);
    assert!(printed.is_empty());
    assert_eq!(queue.waiting().len(), 4);
    assert_eq!(queue.waiting().front(), Some(&Job::new("Minutes", 3)));
}

#[test]
fn running_an_empty_queue_prints_nothing() {
    let mut queue = PrintQueue::new();
    assert!(queue.run(500).is_empty());
}
