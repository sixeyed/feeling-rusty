mod common;

use common::{lines, sample_chunks, within_two_seconds};
use l6_log_crunch::tally_statuses;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Tally = Arc<Mutex<HashMap<u16, usize>>>;

fn empty_tally() -> Tally {
    Arc::new(Mutex::new(HashMap::new()))
}

/// Runs `tally_statuses` on a thread of its own, giving it a clone of the
/// test's tally, and waits up to two seconds for it to return.
fn tally(chunks: Vec<Vec<String>>, tally: &Tally) {
    let tally = Arc::clone(tally);
    within_two_seconds(
        "the status tally",
        "is a thread holding the tally's lock while it waits for another?",
        move || tally_statuses(chunks, tally),
    );
}

#[test]
fn counts_each_status_across_all_chunks() {
    let shared = empty_tally();
    tally(sample_chunks(), &shared);

    let expected = HashMap::from([
        (200, 4),
        (201, 1),
        (204, 1),
        (404, 1),
        (500, 1),
        (502, 1),
        (503, 1),
    ]);
    assert_eq!(*shared.lock().unwrap(), expected);
}

#[test]
fn adds_to_counts_that_are_already_there() {
    let shared = empty_tally();
    shared.lock().unwrap().insert(200, 100);
    shared.lock().unwrap().insert(418, 1);

    tally(sample_chunks(), &shared);

    let counts = shared.lock().unwrap();
    assert_eq!(counts[&200], 104);
    assert_eq!(counts[&418], 1);
}

#[test]
fn lines_that_do_not_parse_are_left_out() {
    let shared = empty_tally();
    tally(
        vec![lines(&["nonsense", "GET / 200 1"]), lines(&["", "GET /"])],
        &shared,
    );
    assert_eq!(*shared.lock().unwrap(), HashMap::from([(200, 1)]));
}

#[test]
fn all_workers_have_finished_and_let_go_of_the_tally() {
    let shared = empty_tally();
    tally(sample_chunks(), &shared);
    assert_eq!(
        Arc::strong_count(&shared),
        1,
        "every clone handed to a worker should be dropped by the time the function returns"
    );
}

#[test]
fn many_chunks_lose_no_updates() {
    let chunks: Vec<Vec<String>> = (0..8)
        .map(|_| vec!["GET /busy 200 1".to_string(); 1000])
        .collect();
    let shared = empty_tally();
    tally(chunks, &shared);
    assert_eq!(shared.lock().unwrap()[&200], 8000);
}
