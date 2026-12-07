//! Stretch 2: collecting into other collections.

use std::collections::{HashMap, HashSet};

use crate::{clock, Runner};

/// A time from the timing mat that isn't a number of seconds.
#[derive(Debug, PartialEq)]
pub struct BadTime(pub String);

/// Every runner's name, looked up by bib.
pub fn names_by_bib(runners: &[Runner]) -> HashMap<u32, &str> {
    let mut names = HashMap::new();
    for runner in runners {
        names.insert(runner.bib, runner.name.as_str());
    }
    names
}

/// How many different clubs are in the field.
pub fn club_count(runners: &[Runner]) -> usize {
    let mut clubs = HashSet::new();
    for runner in runners {
        clubs.insert(runner.club.as_str());
    }
    clubs.len()
}

/// The results sheet: one line per finisher, in bib order, like
/// `101 Ana Lima 31:05`, each ending in a newline.
pub fn results_sheet(runners: &[Runner]) -> String {
    let mut sheet = String::new();
    for runner in runners {
        if let Some(seconds) = runner.seconds {
            let line = format!("{} {} {}\n", runner.bib, runner.name, clock(seconds));
            sheet.push_str(&line);
        }
    }
    sheet
}

/// Reads the timing mat's entries as seconds, stopping at the first entry
/// that isn't a number.
pub fn parse_times(entries: &[&str]) -> Result<Vec<u32>, BadTime> {
    let mut times = Vec::new();
    for entry in entries {
        let time = entry.parse().map_err(|_| BadTime(entry.to_string()))?;
        times.push(time);
    }
    Ok(times)
}
