//! Stretch 1: one answer from the whole field.

use crate::{finishers, Runner};

/// The fastest finisher. In a dead heat, the runner listed first wins.
pub fn winner(runners: &[Runner]) -> Option<&Runner> {
    finishers(runners).min_by_key(|runner| runner.seconds)
}

/// The runner wearing `bib`, if there is one.
pub fn find_runner(runners: &[Runner], bib: u32) -> Option<&Runner> {
    runners.iter().find(|runner| runner.bib == bib)
}

/// Whether every runner from `club` finished.
pub fn club_all_finished(runners: &[Runner], club: &str) -> bool {
    runners
        .iter()
        .filter(|runner| runner.club == club)
        .all(|runner| runner.seconds.is_some())
}

/// The mean of some times, rounded down, or `None` if there are none.
pub fn average_time(times: impl Iterator<Item = u32>) -> Option<u32> {
    let (total, count) = times.fold((0, 0), |(total, count), time| (total + time, count + 1));
    total.checked_div(count)
}
