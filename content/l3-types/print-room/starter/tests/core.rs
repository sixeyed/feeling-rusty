use l3_print_room::{Job, PrintQueue};

#[test]
fn a_new_job_keeps_its_document_and_pages() {
    let job = Job::new("Minutes", 3);
    assert_eq!(job.document, "Minutes");
    assert_eq!(job.pages, 3);
}

#[test]
fn a_new_queue_is_empty() {
    let mut queue = PrintQueue::new();
    assert!(queue.waiting().is_empty());
    assert_eq!(queue.pages_waiting(), 0);
    assert_eq!(queue.next_job(), None);
}

#[test]
fn jobs_come_out_in_the_order_they_went_in() {
    let mut queue = PrintQueue::new();
    queue.submit(Job::new("Minutes", 3));
    queue.submit(Job::new("Agenda", 1));
    queue.submit(Job::new("Rota", 2));
    assert_eq!(queue.next_job(), Some(Job::new("Minutes", 3)));
    assert_eq!(queue.next_job(), Some(Job::new("Agenda", 1)));
    assert_eq!(queue.next_job(), Some(Job::new("Rota", 2)));
    assert_eq!(queue.next_job(), None);
}

#[test]
fn waiting_shows_the_next_job_at_the_front_and_the_newest_at_the_back() {
    let mut queue = PrintQueue::new();
    queue.submit(Job::new("Minutes", 3));
    queue.submit(Job::new("Agenda", 1));
    queue.submit(Job::new("Rota", 2));
    assert_eq!(queue.waiting().len(), 3);
    assert_eq!(queue.waiting().front(), Some(&Job::new("Minutes", 3)));
    assert_eq!(queue.waiting().back(), Some(&Job::new("Rota", 2)));
}

#[test]
fn a_jammed_job_goes_back_to_the_front() {
    let mut queue = PrintQueue::new();
    queue.submit(Job::new("Minutes", 3));
    queue.submit(Job::new("Agenda", 1));
    let job = queue.next_job().unwrap();
    queue.submit(Job::new("Rota", 2));
    queue.jammed(job);
    assert_eq!(queue.next_job(), Some(Job::new("Minutes", 3)));
    assert_eq!(queue.next_job(), Some(Job::new("Agenda", 1)));
    assert_eq!(queue.next_job(), Some(Job::new("Rota", 2)));
}

#[test]
fn pages_waiting_adds_up_every_job_still_in_the_queue() {
    let mut queue = PrintQueue::new();
    queue.submit(Job::new("Minutes", 3));
    queue.submit(Job::new("Agenda", 1));
    queue.submit(Job::new("Annual report", 40));
    assert_eq!(queue.pages_waiting(), 44);
    queue.next_job();
    assert_eq!(queue.pages_waiting(), 41);
}
