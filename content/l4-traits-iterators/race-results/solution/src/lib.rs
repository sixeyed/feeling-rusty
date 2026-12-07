//! Race results: the timing library behind a running club's 10k.
//!
//! The field is a list of runners in bib order. Each stage of the challenge
//! has a file of its own: this one, then `stretch1.rs`, `stretch2.rs` and
//! `stretch3.rs`.

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// One runner in the race.
#[derive(Debug, Clone, PartialEq)]
pub struct Runner {
    /// The number on the runner's vest.
    pub bib: u32,
    pub name: String,
    pub club: String,
    /// The finishing time in seconds, or `None` if the runner didn't finish.
    pub seconds: Option<u32>,
}

impl Runner {
    /// A runner with a bib, a name, a club and a finishing time.
    pub fn new(bib: u32, name: &str, club: &str, seconds: Option<u32>) -> Runner {
        Runner {
            bib,
            name: name.to_string(),
            club: club.to_string(),
            seconds,
        }
    }
}

/// A time in seconds as minutes and seconds, like `31:05`.
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

// ---- Core: the results table ----

/// The runners who finished, in bib order. The caller decides what to do
/// with them: count them, collect them, or stop at the first.
pub fn finishers(runners: &[Runner]) -> impl Iterator<Item = &Runner> {
    runners.iter().filter(|runner| runner.seconds.is_some())
}

/// The bibs of the runners who didn't finish, in bib order.
pub fn non_finishers(runners: &[Runner]) -> Vec<u32> {
    runners
        .iter()
        .filter(|runner| runner.seconds.is_none())
        .map(|runner| runner.bib)
        .collect()
}

/// Copies of the runners from one club, in bib order, for the club's own
/// results page.
pub fn club_runners(runners: &[Runner], club: &str) -> Vec<Runner> {
    runners
        .iter()
        .filter(|runner| runner.club == club)
        .cloned()
        .collect()
}

/// The times strictly under `limit` seconds, in the order given.
pub fn times_under(times: &[u32], limit: u32) -> Vec<u32> {
    times.iter().copied().filter(|&time| time < limit).collect()
}
