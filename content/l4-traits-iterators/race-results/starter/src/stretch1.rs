//! Stretch 1: one answer from the whole field.

use crate::Runner;

/// The fastest finisher. In a dead heat, the runner listed first wins.
pub fn winner(runners: &[Runner]) -> Option<&Runner> {
    let mut best: Option<&Runner> = None;
    let mut best_seconds = 0;
    for runner in runners {
        if let Some(seconds) = runner.seconds {
            if best.is_none() || seconds < best_seconds {
                best = Some(runner);
                best_seconds = seconds;
            }
        }
    }
    best
}

/// The runner wearing `bib`, if there is one.
pub fn find_runner(runners: &[Runner], bib: u32) -> Option<&Runner> {
    let mut found = None;
    for runner in runners {
        if runner.bib == bib {
            found = Some(runner);
            break;
        }
    }
    found
}

/// Whether every runner from `club` finished.
pub fn club_all_finished(runners: &[Runner], club: &str) -> bool {
    let mut all_in = true;
    for runner in runners {
        if runner.club == club && runner.seconds.is_none() {
            all_in = false;
        }
    }
    all_in
}

/// The mean of some times, rounded down, or `None` if there are none.
pub fn average_time(times: impl Iterator<Item = u32>) -> Option<u32> {
    let mut total = 0;
    let mut count = 0;
    for time in times {
        total += time;
        count += 1;
    }
    total.checked_div(count)
}
