mod common;

use common::lines;
use l6_log_crunch::Cruncher;
use std::thread;

fn sample() -> Vec<String> {
    lines(&[
        "GET /orders 200 35",
        "GET /reports 200 4000",
        "not a log line",
        "POST /orders 201 120",
        "GET /export 200 9000",
        "GET /orders 500 900",
        "GET /health 200 1",
    ])
}

#[test]
fn finds_the_slowest_line() {
    let log = sample();
    let cruncher = Cruncher::new();
    assert_eq!(cruncher.slowest(&log, 3), Some("GET /export 200 9000"));
}

#[test]
fn hands_back_the_callers_line_not_a_copy() {
    let log = sample();
    let cruncher = Cruncher::new();
    let slowest = cruncher.slowest(&log, 2).unwrap();
    assert!(
        std::ptr::eq(slowest, log[4].as_str()),
        "the result should borrow from the input slice"
    );
}

#[test]
fn ignored_paths_are_left_out() {
    let log = sample();
    let cruncher = Cruncher::new();
    assert!(!cruncher.is_ignored("/export"));

    cruncher.ignore("/export");
    assert!(cruncher.is_ignored("/export"));
    assert_eq!(cruncher.slowest(&log, 3), Some("GET /reports 200 4000"));

    cruncher.ignore("/reports");
    assert_eq!(cruncher.slowest(&log, 3), Some("GET /orders 500 900"));
}

#[test]
fn same_answer_whatever_the_worker_count() {
    let log = sample();
    let cruncher = Cruncher::new();
    for workers in [0, 1, 2, 3, 7, 50] {
        assert_eq!(
            cruncher.slowest(&log, workers),
            Some("GET /export 200 9000"),
            "with {workers} workers"
        );
    }
}

#[test]
fn earliest_line_wins_a_tie() {
    let log = lines(&[
        "GET /a 200 10",
        "GET /b 200 70",
        "GET /c 200 70",
        "GET /d 200 70",
    ]);
    let cruncher = Cruncher::new();
    for workers in 1..=4 {
        let slowest = cruncher.slowest(&log, workers).unwrap();
        assert!(
            std::ptr::eq(slowest, log[1].as_str()),
            "with {workers} workers"
        );
    }
}

#[test]
fn nothing_to_report_is_none() {
    let cruncher = Cruncher::new();
    assert_eq!(cruncher.slowest(&[], 4), None);
    assert_eq!(cruncher.slowest(&lines(&["junk", "more junk"]), 4), None);

    cruncher.ignore("/only");
    assert_eq!(cruncher.slowest(&lines(&["GET /only 200 5"]), 4), None);
}

#[test]
fn one_cruncher_can_be_shared_between_threads() {
    let log = sample();
    let cruncher = Cruncher::new();
    thread::scope(|scope| {
        let reader = scope.spawn(|| cruncher.slowest(&log, 2));
        let other_reader = scope.spawn(|| cruncher.slowest(&log, 3));
        assert_eq!(reader.join().unwrap(), Some("GET /export 200 9000"));
        assert_eq!(other_reader.join().unwrap(), Some("GET /export 200 9000"));
    });
    cruncher.ignore("/export");
    assert!(cruncher.is_ignored("/export"));
}
