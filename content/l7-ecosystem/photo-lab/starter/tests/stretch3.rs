mod common;

use common::batch;
use l7_photo_lab::timing::{time_runs, Timings};
use l7_photo_lab::{develop, develop_batch, sequential_or_parallel};
use std::cell::Cell;
use std::time::Duration;

fn millis(values: &[u64]) -> Timings {
    Timings {
        durations: values.iter().map(|&ms| Duration::from_millis(ms)).collect(),
    }
}

#[test]
fn time_runs_runs_the_work_as_many_times_as_it_is_asked() {
    let mut calls = 0;
    let timings = time_runs(7, || {
        calls += 1;
        calls
    });
    assert_eq!(calls, 7, "the work should run 7 times");
    assert_eq!(timings.durations.len(), 7, "one duration for each run");
}

#[test]
fn time_runs_with_no_runs_never_runs_the_work() {
    let mut calls = 0;
    let timings = time_runs(0, || calls += 1);
    assert_eq!(calls, 0);
    assert_eq!(timings.durations, Vec::<Duration>::new());
    assert_eq!(timings.median(), None);
}

#[test]
fn the_median_of_an_odd_number_is_the_middle_one() {
    assert_eq!(
        millis(&[40, 3, 12, 9, 500]).median(),
        Some(Duration::from_millis(12))
    );
    assert_eq!(millis(&[8]).median(), Some(Duration::from_millis(8)));
}

#[test]
fn the_median_of_an_even_number_is_halfway_between_the_middle_two() {
    assert_eq!(
        millis(&[10, 1, 4, 3]).median(),
        Some(Duration::from_micros(3500)),
        "sorted, the middle two are 3ms and 4ms"
    );
}

#[test]
fn a_batch_smaller_than_the_size_stays_sequential() {
    let sequential_ran = Cell::new(false);
    let parallel_ran = Cell::new(false);
    let answer = sequential_or_parallel(
        9,
        10,
        || {
            sequential_ran.set(true);
            "sequential"
        },
        || {
            parallel_ran.set(true);
            "parallel"
        },
    );
    assert_eq!(answer, "sequential", "9 is fewer than 10");
    assert!(
        sequential_ran.get() && !parallel_ran.get(),
        "only the sequential path runs"
    );
}

#[test]
fn a_batch_of_the_size_or_more_goes_parallel() {
    for batch_size in [10, 11, 1000] {
        let sequential_ran = Cell::new(false);
        let parallel_ran = Cell::new(false);
        let answer = sequential_or_parallel(
            batch_size,
            10,
            || {
                sequential_ran.set(true);
                "sequential"
            },
            || {
                parallel_ran.set(true);
                "parallel"
            },
        );
        assert_eq!(
            answer, "parallel",
            "a batch of {batch_size}, parallel from 10"
        );
        assert!(
            parallel_ran.get() && !sequential_ran.get(),
            "only the parallel path runs"
        );
    }
}

#[test]
fn develop_batch_gives_the_same_prints_either_side_of_the_size() {
    let photos = batch(20);
    let expected: Vec<_> = photos.iter().map(develop).collect();
    for parallel_from in [0, 1, 19, 20, 21, 100] {
        assert_eq!(
            develop_batch(&photos, parallel_from),
            expected,
            "20 photos, parallel from {parallel_from}"
        );
    }
}
