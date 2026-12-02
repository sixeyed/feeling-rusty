//! The noticeboard. Entries are `(name, minutes)` pairs: who is waiting and
//! how many minutes they have been told to expect.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch3;`.

/// Puts a new arrival into a list that is kept in order of wait, shortest
/// first: they go in front of the first person whose wait is longer than
/// theirs, or at the back if nobody's is. Returns the position they were
/// given, counting from zero.
pub fn slot_in(queue: &mut Vec<(String, u32)>, name: &str, minutes: u32) -> usize {
    let position;
    let mut i = 0;
    while i < queue.len() {
        if queue[i].1 > minutes {
            position = i;
            break;
        }
        i += 1;
    }
    queue.insert(position, (name.to_string(), minutes));
    position
}

/// A line for the noticeboard about the entry at `index`, like
/// `Asha: medium wait`. Under 15 minutes is "short", under 45 is "medium"
/// and anything else is "long".
pub fn wait_band(queue: &[(String, u32)], index: usize) -> String {
    let minutes = queue[index].1;
    let band;
    if minutes < 15 {
        band = "short";
    } else if minutes < 45 {
        band = "medium";
    } else if minutes >= 45 {
        band = "long";
    }
    format!("{}: {band} wait", queue[index].0)
}

/// Names whoever has been told to expect the longest wait (the one nearest
/// the front, if several are equal), like
/// `Noor has the longest wait: 50 minutes`.
///
/// The list must not be empty.
pub fn longest_wait(queue: &[(String, u32)]) -> String {
    let longest;
    longest = 0;
    let mut i = 1;
    while i < queue.len() {
        if queue[i].1 > queue[longest].1 {
            longest = i;
        }
        i += 1;
    }
    format!(
        "{} has the longest wait: {} minutes",
        queue[longest].0, queue[longest].1
    )
}
