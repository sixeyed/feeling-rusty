//! Shared tab: who owes what at the end of a night out.
//!
//! The tab is a list of `(name, pence owed)` pairs, in the order people
//! joined it. All money is in whole pence.

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// Everything owed on the tab, in pence.
pub fn total(tab: &[(String, u32)]) -> u32 {
    let mut sum = 0;
    for entry in tab {
        sum += entry.1;
    }
    sum
}

/// What `name` owes, in pence. Someone who isn't on the tab owes nothing.
pub fn owed_by(tab: &[(String, u32)], name: &str) -> u32 {
    for entry in tab {
        if entry.0 == name {
            return entry.1;
        }
    }
    0
}

/// Puts `name` on the end of the tab, owing nothing, and returns true.
/// Returns false, and changes nothing, if they are already on it.
pub fn join(tab: &mut Vec<(String, u32)>, name: &str) -> bool {
    for entry in tab.iter() {
        if entry.0 == name {
            return false;
        }
    }
    tab.push((name.to_string(), 0));
    true
}

/// Takes `name` off the tab and returns what they owed, so they can pay it
/// at the bar on their way out. Returns 0, and changes nothing, if they
/// aren't on the tab.
pub fn leave(tab: &mut Vec<(String, u32)>, name: &str) -> u32 {
    let mut i = 0;
    while i < tab.len() {
        if tab[i].0 == name {
            let entry = tab.remove(i);
            return entry.1;
        }
        i += 1;
    }
    0
}
