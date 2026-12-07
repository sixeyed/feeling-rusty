//! Stretch 2: collecting into other collections.

use std::collections::{HashMap, HashSet};

use crate::{clock, Runner};

/// A time from the timing mat that isn't a number of seconds.
#[derive(Debug, PartialEq)]
pub struct BadTime(pub String);

/// Every runner's name, looked up by bib.
pub fn names_by_bib(runners: &[Runner]) -> HashMap<u32, &str> {
    runners
        .iter()
        .map(|runner| (runner.bib, runner.name.as_str()))
        .collect()
}

/// How many different clubs are in the field.
pub fn club_count(runners: &[Runner]) -> usize {
    runners
        .iter()
        .map(|runner| runner.club.as_str())
        .collect::<HashSet<_>>()
        .len()
}

/// The results sheet: one line per finisher, in bib order, like
/// `101 Ana Lima 31:05`, each ending in a newline.
pub fn results_sheet(runners: &[Runner]) -> String {
    runners
        .iter()
        .filter_map(|runner| {
            runner
                .seconds
                .map(|seconds| format!("{} {} {}\n", runner.bib, runner.name, clock(seconds)))
        })
        .collect()
}

/// Reads the timing mat's entries as seconds, stopping at the first entry
/// that isn't a number.
pub fn parse_times(entries: &[&str]) -> Result<Vec<u32>, BadTime> {
    entries
        .iter()
        .map(|entry| entry.parse().map_err(|_| BadTime(entry.to_string())))
        .collect()
}
