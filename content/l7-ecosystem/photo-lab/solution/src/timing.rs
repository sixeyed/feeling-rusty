//! A small harness for finding out whether something was worth it.

use std::hint::black_box;
use std::time::{Duration, Instant};

/// How long each run took, in the order they ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timings {
    pub durations: Vec<Duration>,
}

impl Timings {
    /// The middle duration once they're sorted, or the mean of the middle
    /// two when there's an even number of them. `None` when there are none.
    pub fn median(&self) -> Option<Duration> {
        let mut sorted = self.durations.clone();
        sorted.sort();
        let middle = sorted.len() / 2;
        match sorted.len() {
            0 => None,
            len if len % 2 == 1 => Some(sorted[middle]),
            _ => Some((sorted[middle - 1] + sorted[middle]) / 2),
        }
    }
}

/// Runs `work` `runs` times, timing each run on its own.
///
/// What `work` returns goes through `black_box`, so that the compiler can't
/// decide the work is unused and leave it out.
pub fn time_runs<T>(runs: usize, mut work: impl FnMut() -> T) -> Timings {
    let mut durations = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        black_box(work());
        durations.push(start.elapsed());
    }
    Timings { durations }
}
