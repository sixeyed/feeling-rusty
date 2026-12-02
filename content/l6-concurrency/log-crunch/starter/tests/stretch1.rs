mod common;

use common::{lines, sample_chunks};
use l6_log_crunch::tally_statuses;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

fn empty_tally() -> Arc<Mutex<HashMap<u16, usize>>> {
    Arc::new(Mutex::new(HashMap::new()))
}

#[test]
fn counts_each_status_across_all_chunks() {
    let tally = empty_tally();
    tally_statuses(sample_chunks(), Arc::clone(&tally));

    let expected = HashMap::from([
        (200, 4),
        (201, 1),
        (204, 1),
        (404, 1),
        (500, 1),
        (502, 1),
        (503, 1),
    ]);
    assert_eq!(*tally.lock().unwrap(), expected);
}

#[test]
fn adds_to_counts_that_are_already_there() {
    let tally = empty_tally();
    tally.lock().unwrap().insert(200, 100);
    tally.lock().unwrap().insert(418, 1);

    tally_statuses(sample_chunks(), Arc::clone(&tally));

    let tally = tally.lock().unwrap();
    assert_eq!(tally[&200], 104);
    assert_eq!(tally[&418], 1);
}

#[test]
fn lines_that_do_not_parse_are_left_out() {
    let tally = empty_tally();
    tally_statuses(
        vec![lines(&["nonsense", "GET / 200 1"]), lines(&["", "GET /"])],
        Arc::clone(&tally),
    );
    assert_eq!(*tally.lock().unwrap(), HashMap::from([(200, 1)]));
}

#[test]
fn all_workers_have_finished_and_let_go_of_the_tally() {
    let tally = empty_tally();
    tally_statuses(sample_chunks(), Arc::clone(&tally));
    assert_eq!(
        Arc::strong_count(&tally),
        1,
        "every clone handed to a worker should be dropped by the time the function returns"
    );
}

#[test]
fn many_chunks_lose_no_updates() {
    let chunks: Vec<Vec<String>> = (0..16)
        .map(|_| vec!["GET /busy 200 1".to_string(); 500])
        .collect();
    let tally = empty_tally();
    tally_statuses(chunks, Arc::clone(&tally));
    assert_eq!(tally.lock().unwrap()[&200], 8000);
}
