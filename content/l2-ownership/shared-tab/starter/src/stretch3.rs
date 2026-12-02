//! Closing time. The tab is a list of `(name, pence owed)` pairs.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

use crate::total;

/// The names of everyone who owes nothing, in tab order.
pub fn settled_names(tab: &[(String, u32)]) -> Vec<String> {
    let mut names = Vec::new();
    for entry in tab {
        if entry.1.clone() == 0 {
            names.push(entry.0.clone());
        }
    }
    names
}

/// Takes everyone who owes nothing off the tab.
fn remove_settled(mut tab: Vec<(String, u32)>) {
    let mut i = 0;
    while i < tab.len() {
        if tab[i].1 == 0 {
            tab.remove(i);
        } else {
            i += 1;
        }
    }
}

/// Adds a tip of `percent` per cent to what each person owes, rounded down
/// to a whole penny.
fn add_tip(mut tab: Vec<(String, u32)>, percent: u32) {
    for entry in tab.iter_mut() {
        entry.1 += entry.1.clone() * percent / 100;
    }
}

/// Closes the tab for the night: everyone who owes nothing is taken off it,
/// a tip of `tip_percent` per cent is added to what each person left on it
/// owes, and the total now due is returned.
pub fn close(tab: &mut Vec<(String, u32)>, tip_percent: u32) -> u32 {
    remove_settled(tab.clone());
    add_tip(tab.clone(), tip_percent.clone());
    total(tab)
}
