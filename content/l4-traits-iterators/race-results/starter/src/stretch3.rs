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
    let mut bibs = Vec::new();
    for runner in runners {
        if bibs.len() == count {
            break;
        }
        if confirmed(runner) {
            bibs.push(runner.bib);
        }
    }
    bibs
}

/// The first `count` bib numbers from `from` upwards that nobody in the
/// field is wearing.
pub fn free_bibs(runners: &[Runner], from: u32, count: usize) -> Vec<u32> {
    let mut bibs = Vec::new();
    for bib in from.. {
        if bibs.len() == count {
            break;
        }
        let mut taken = false;
        for runner in runners {
            if runner.bib == bib {
                taken = true;
            }
        }
        if !taken {
            bibs.push(bib);
        }
    }
    bibs
}

/// Adds `seconds` to every finishing time. Runners who didn't finish still
/// have no time.
pub fn adjust_times(runners: &mut [Runner], seconds: u32) {
    for runner in runners {
        if let Some(time) = &mut runner.seconds {
            *time += seconds;
        }
    }
}

/// The names of the runners who finished, in bib order. This copies every
/// name, although the field is dropped as soon as the function returns.
pub fn finisher_names(runners: Vec<Runner>) -> Vec<String> {
    let mut names = Vec::new();
    for runner in &runners {
        if runner.seconds.is_some() {
            names.push(runner.name.clone());
        }
    }
    names
}
