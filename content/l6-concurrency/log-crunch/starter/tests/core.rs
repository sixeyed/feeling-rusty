mod common;

use common::{lines, sample_chunks};
use l6_log_crunch::{crunch_chunk, crunch_chunks, total, Stats};
use std::collections::HashSet;
use std::thread;

#[test]
fn returns_one_report_per_chunk() {
    let reports = crunch_chunks(sample_chunks());
    assert_eq!(reports.len(), 3);
}

#[test]
fn reports_are_in_chunk_order() {
    let chunks = sample_chunks();
    let expected: Vec<Stats> = chunks.iter().map(|chunk| crunch_chunk(chunk)).collect();
    let actual: Vec<Stats> = crunch_chunks(chunks).iter().map(|r| r.stats).collect();
    assert_eq!(actual, expected);
}

#[test]
fn every_chunk_runs_on_its_own_thread() {
    let reports = crunch_chunks(sample_chunks());
    let distinct: HashSet<_> = reports.iter().map(|r| r.thread).collect();
    assert_eq!(distinct.len(), 3, "each chunk should get its own thread");
}

#[test]
fn no_chunk_runs_on_the_calling_thread() {
    let me = thread::current().id();
    let reports = crunch_chunks(sample_chunks());
    assert!(reports.iter().all(|r| r.thread != me));
}

#[test]
fn no_chunks_means_no_reports() {
    assert!(crunch_chunks(Vec::new()).is_empty());
}

#[test]
fn total_adds_up_every_report() {
    let reports = crunch_chunks(sample_chunks());
    assert_eq!(
        total(&reports),
        Stats {
            requests: 10,
            errors: 3,
            total_ms: 4641,
            skipped: 2,
        }
    );
}

#[test]
fn total_of_nothing_is_all_zeroes() {
    assert_eq!(total(&[]), Stats::default());
    let reports = crunch_chunks(vec![lines(&[])]);
    assert_eq!(total(&reports), Stats::default());
}
