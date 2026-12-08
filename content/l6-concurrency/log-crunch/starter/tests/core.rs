mod common;

use common::{lines, sample_chunks, within_two_seconds};
use l6_log_crunch::{crunch_chunk, crunch_chunks, crunch_pool, total, Stats};
use std::collections::HashSet;
use std::sync::{Barrier, Mutex};
use std::thread::{self, ThreadId};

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

fn nothing() {}

/// The sample's three chunks, twice over.
fn six_chunks() -> Vec<Vec<String>> {
    let mut chunks = sample_chunks();
    chunks.extend(sample_chunks());
    chunks
}

const NO_CHUNK: &str = "is a worker waiting for a chunk that will never come?";

#[test]
fn a_pool_crunches_every_chunk_in_order_on_at_most_its_workers() {
    let chunks = six_chunks();
    let expected: Vec<Stats> = chunks.iter().map(|chunk| crunch_chunk(chunk)).collect();
    let (caller, reports) = within_two_seconds(
        "a pool of two workers crunching six chunks",
        NO_CHUNK,
        move || (thread::current().id(), crunch_pool(chunks, 2, nothing)),
    );
    let stats: Vec<Stats> = reports.iter().map(|r| r.stats).collect();
    assert_eq!(stats, expected, "one report per chunk, in chunk order");
    let workers: HashSet<ThreadId> = reports.iter().map(|r| r.thread).collect();
    assert!(
        workers.len() <= 2,
        "two workers should mean two threads at most, not {}",
        workers.len()
    );
    assert!(
        !workers.contains(&caller),
        "the chunks should be crunched on the workers' threads, not the caller's"
    );

    let reports = within_two_seconds(
        "a pool of 0 workers crunching three chunks",
        NO_CHUNK,
        move || crunch_pool(sample_chunks(), 0, nothing),
    );
    let workers: HashSet<ThreadId> = reports.iter().map(|r| r.thread).collect();
    assert_eq!(reports.len(), 3);
    assert_eq!(workers.len(), 1, "no workers should count as one");

    let reports = within_two_seconds(
        "a pool of four workers with no chunks",
        NO_CHUNK,
        move || crunch_pool(Vec::new(), 4, nothing),
    );
    assert!(reports.is_empty());
}

/// The starting signal for the next test: each of its three workers records
/// its thread's id and then waits at the barrier, which lets them all through
/// only once all three are waiting there.
static STARTED: Mutex<Vec<ThreadId>> = Mutex::new(Vec::new());
static ALL_THREE_STARTED: Barrier = Barrier::new(3);

fn wait_for_all_three_workers() {
    STARTED.lock().unwrap().push(thread::current().id());
    ALL_THREE_STARTED.wait();
}

#[test]
fn a_pool_s_workers_all_run_at_once() {
    let chunks = six_chunks();
    let (caller, reports) = within_two_seconds(
        "three workers that each wait until all three have started",
        "are all three workers running at the same time?",
        move || {
            let caller = thread::current().id();
            (caller, crunch_pool(chunks, 3, wait_for_all_three_workers))
        },
    );
    let started = STARTED.lock().unwrap().clone();
    assert_eq!(
        started.len(),
        3,
        "started should be called once by each of the three workers"
    );
    assert!(
        !started.contains(&caller),
        "started should be called on the workers' threads, not the caller's"
    );
    for report in &reports {
        assert!(
            started.contains(&report.thread),
            "every chunk should be crunched by one of the workers that called started"
        );
    }
}
