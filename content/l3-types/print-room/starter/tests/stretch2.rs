use l3_print_room::{Job, PrintRoom, Priority};

#[test]
fn priorities_rank_low_then_normal_then_urgent() {
    assert!(Priority::Low < Priority::Normal);
    assert!(Priority::Normal < Priority::Urgent);
    assert!(Priority::Urgent > Priority::Low);
}

#[test]
fn an_empty_room_has_nothing_to_print() {
    let mut room = PrintRoom::new();
    assert!(room.waiting().is_empty());
    assert_eq!(room.next_job(), None);
}

#[test]
fn the_most_urgent_job_prints_first_whatever_order_they_arrived_in() {
    let mut room = PrintRoom::new();
    room.submit(Job::new("Newsletter", 8), Priority::Low);
    room.submit(Job::new("Minutes", 3), Priority::Normal);
    room.submit(Job::new("Boarding passes", 2), Priority::Urgent);
    assert_eq!(room.next_job(), Some(Job::new("Boarding passes", 2)));
    assert_eq!(room.next_job(), Some(Job::new("Minutes", 3)));
    assert_eq!(room.next_job(), Some(Job::new("Newsletter", 8)));
    assert_eq!(room.next_job(), None);
}

#[test]
fn an_urgent_job_submitted_later_still_jumps_the_queue() {
    let mut room = PrintRoom::new();
    room.submit(Job::new("Report", 12), Priority::Normal);
    room.submit(Job::new("Flyer", 1), Priority::Low);
    assert_eq!(room.next_job(), Some(Job::new("Report", 12)));
    room.submit(Job::new("Visa form", 4), Priority::Urgent);
    assert_eq!(room.next_job(), Some(Job::new("Visa form", 4)));
    assert_eq!(room.next_job(), Some(Job::new("Flyer", 1)));
}

#[test]
fn peeking_at_the_waiting_jobs_shows_the_most_urgent_without_taking_it() {
    let mut room = PrintRoom::new();
    room.submit(Job::new("Minutes", 3), Priority::Normal);
    room.submit(Job::new("Boarding passes", 2), Priority::Urgent);
    room.submit(Job::new("Newsletter", 8), Priority::Low);
    let top = room.waiting().peek().unwrap();
    assert_eq!(top.priority, Priority::Urgent);
    assert_eq!(top.job, Job::new("Boarding passes", 2));
    assert_eq!(room.waiting().len(), 3);
}
