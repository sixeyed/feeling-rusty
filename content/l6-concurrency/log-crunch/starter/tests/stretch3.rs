mod common;

use common::{lines, within_two_seconds};
use l6_log_crunch::Cruncher;
use std::thread;

const A_LOCK: &str = "is a thread waiting for a lock that is never let go?";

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

/// Searches `log` with a new cruncher on a thread of its own, and says which
/// of the log's own lines `slowest` lent back, by its index in the log. A
/// line that isn't one of the log's own, a copy, comes back as `Err` with
/// its text.
fn slowest_line(log: Vec<String>, workers: usize) -> Option<Result<usize, String>> {
    within_two_seconds("a search for the slowest line", A_LOCK, move || {
        Cruncher::new().slowest(&log, workers).map(|found| {
            log.iter()
                .position(|line| std::ptr::eq(line.as_str(), found))
                .ok_or_else(|| found.to_string())
        })
    })
}

#[test]
fn finds_the_slowest_line() {
    let found = within_two_seconds("a search for the slowest line", A_LOCK, || {
        let log = sample();
        Cruncher::new().slowest(&log, 3).map(str::to_string)
    });
    assert_eq!(found.as_deref(), Some("GET /export 200 9000"));
}

#[test]
fn hands_back_the_callers_line_not_a_copy() {
    assert_eq!(
        slowest_line(sample(), 2),
        Some(Ok(4)),
        "the result should borrow line 4 from the input slice, not a copy of it"
    );
}

#[test]
fn ignored_paths_are_left_out() {
    let (before, after, without_export, without_reports) =
        within_two_seconds("a cruncher that ignores two paths", A_LOCK, || {
            let log = sample();
            let cruncher = Cruncher::new();
            let before = cruncher.is_ignored("/export");
            cruncher.ignore("/export");
            let after = cruncher.is_ignored("/export");
            let without_export = cruncher.slowest(&log, 3).map(str::to_string);
            cruncher.ignore("/reports");
            let without_reports = cruncher.slowest(&log, 3).map(str::to_string);
            (before, after, without_export, without_reports)
        });
    assert!(!before, "a new cruncher should ignore nothing");
    assert!(after, "ignore should make is_ignored true");
    assert_eq!(without_export.as_deref(), Some("GET /reports 200 4000"));
    assert_eq!(without_reports.as_deref(), Some("GET /orders 500 900"));
}

#[test]
fn same_answer_whatever_the_worker_count() {
    for workers in [0, 1, 2, 3, 7, 50] {
        assert_eq!(
            slowest_line(sample(), workers),
            Some(Ok(4)),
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
    for workers in 1..=4 {
        assert_eq!(
            slowest_line(log.clone(), workers),
            Some(Ok(1)),
            "with {workers} workers, line 1 is the first of the slowest"
        );
    }
}

#[test]
fn nothing_to_report_is_none() {
    let answers = within_two_seconds("searches of three logs", A_LOCK, || {
        let cruncher = Cruncher::new();
        let empty = cruncher.slowest(&[], 4).is_none();
        let junk = cruncher
            .slowest(&lines(&["junk", "more junk"]), 4)
            .is_none();
        cruncher.ignore("/only");
        let ignored = cruncher.slowest(&lines(&["GET /only 200 5"]), 4).is_none();
        (empty, junk, ignored)
    });
    assert_eq!(
        answers,
        (true, true, true),
        "(no lines, no lines that parse, only ignored paths)"
    );
}

#[test]
fn one_cruncher_can_be_shared_between_threads() {
    let (first, second, ignored) =
        within_two_seconds("two readers sharing one cruncher", A_LOCK, || {
            let log = sample();
            let cruncher = Cruncher::new();
            let (first, second) = thread::scope(|scope| {
                let reader = scope.spawn(|| cruncher.slowest(&log, 2).map(str::to_string));
                let other_reader = scope.spawn(|| cruncher.slowest(&log, 3).map(str::to_string));
                (reader.join().unwrap(), other_reader.join().unwrap())
            });
            cruncher.ignore("/export");
            (first, second, cruncher.is_ignored("/export"))
        });
    assert_eq!(first.as_deref(), Some("GET /export 200 9000"));
    assert_eq!(second.as_deref(), Some("GET /export 200 9000"));
    assert!(ignored);
}
