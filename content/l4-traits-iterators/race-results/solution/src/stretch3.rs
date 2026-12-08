//! Stretch 3: lazy chains, and the three ways to go through a `Vec`.

use crate::Runner;

/// The bibs of the first `count` runners, in bib order, that `confirmed`
/// says yes to. Each call to `confirmed` is a look at the finish-line video,
/// so it is called no more often than it has to be.
pub fn confirmed_bibs(
    runners: &[Runner],
    count: usize,
    mut confirmed: impl FnMut(&Runner) -> bool,
) -> Vec<u32> {
    runners
        .iter()
        .filter(|runner| confirmed(runner))
        .take(count)
        .map(|runner| runner.bib)
        .collect()
}

/// The first `count` bib numbers from `from` upwards that nobody in the
/// field is wearing.
pub fn free_bibs(runners: &[Runner], from: u32, count: usize) -> Vec<u32> {
    (from..)
        .filter(|&bib| runners.iter().all(|runner| runner.bib != bib))
        .take(count)
        .collect()
}

/// Adds `seconds` to every finishing time. Runners who didn't finish still
/// have no time.
pub fn adjust_times(runners: &mut [Runner], seconds: u32) {
    runners
        .iter_mut()
        .filter_map(|runner| runner.seconds.as_mut())
        .for_each(|time| *time += seconds);
}

/// The names of the runners who finished, in bib order, moved out of the
/// field.
pub fn finisher_names(runners: Vec<Runner>) -> Vec<String> {
    runners
        .into_iter()
        .filter(|runner| runner.seconds.is_some())
        .map(|runner| runner.name)
        .collect()
}
