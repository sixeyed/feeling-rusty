//! Waiting list: the front desk of a walk-in clinic.
//!
//! The list is a `Vec<String>` of names, with the front of the queue first.

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// Calls the person at the front of the list: they leave the list and
/// their name is returned.
///
/// The list must not be empty.
pub fn call_next(queue: &mut Vec<String>) -> String {
    queue.remove(0)
}

/// A minibus arrives: everyone in `party` joins the back of the list, in
/// the order they got off. Returns how many people joined.
pub fn join_all(queue: &mut Vec<String>, party: Vec<String>) -> usize {
    let joined = party.len();
    for name in party {
        queue.push(name);
    }
    joined
}

/// Closing time: the whole list is split into groups of `size` to be seen
/// tomorrow, in list order. Every group is full except perhaps the last,
/// and there are no empty groups.
///
/// `size` must be at least 1.
pub fn into_groups(queue: Vec<String>, size: usize) -> Vec<Vec<String>> {
    let mut groups = Vec::new();
    let mut group = Vec::new();
    for name in queue {
        group.push(name);
        if group.len() == size {
            groups.push(group);
            group = Vec::new();
        }
    }
    if !group.is_empty() {
        groups.push(group);
    }
    groups
}
