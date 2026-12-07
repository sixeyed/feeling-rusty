//! Checking the door against the guest list. `list` is everyone who was
//! invited and `inside` is everyone who came through the door.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

use std::collections::HashSet;

/// Everyone on the guest list who isn't inside.
pub fn no_shows(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for name in inside {
        if !list.contains(name) {
            names.insert(name.clone());
        }
    }
    names
}

/// Everyone inside who isn't on the guest list.
pub fn gatecrashers(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for name in list {
        if !inside.contains(name) {
            names.insert(name.clone());
        }
    }
    names
}

/// Everyone on the guest list who is inside.
pub fn invited_and_inside(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = list.clone();
    for name in inside {
        names.insert(name.clone());
    }
    names
}
