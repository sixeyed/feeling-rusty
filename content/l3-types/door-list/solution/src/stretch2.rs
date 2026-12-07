//! Checking the door against the guest list. `list` is everyone who was
//! invited and `inside` is everyone who came through the door.

use std::collections::HashSet;

/// Everyone on the guest list who isn't inside.
pub fn no_shows(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for name in list.difference(inside) {
        names.insert(name.clone());
    }
    names
}

/// Everyone inside who isn't on the guest list.
pub fn gatecrashers(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for name in inside.difference(list) {
        names.insert(name.clone());
    }
    names
}

/// Everyone on the guest list who is inside.
pub fn invited_and_inside(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for name in list.intersection(inside) {
        names.insert(name.clone());
    }
    names
}
