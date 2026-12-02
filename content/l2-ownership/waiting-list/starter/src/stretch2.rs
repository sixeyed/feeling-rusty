//! Rearranging the list. Entries are `(name, minutes)` pairs: who is waiting
//! and how many minutes they have been told to expect.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch2;`.

/// Two people agree to swap places. The names change position, and the
/// waits stay where they are: whoever is now at `a` gets the wait that
/// went with position `a`.
pub fn swap_places(queue: &mut [(String, u32)], a: usize, b: usize) {
    let first = &mut queue[a];
    let second = &mut queue[b];
    let name = first.0;
    first.0 = second.0;
    second.0 = name;
}

/// The people at `keep` and `gone` turn out to be together and will be seen
/// together. The entry at `keep` gets both names, like `Asha & Ben`, and
/// the longer of the two waits. The entry at `gone` leaves the list.
///
/// `gone` is always further back in the list than `keep`.
pub fn merge(queue: &mut Vec<(String, u32)>, keep: usize, gone: usize) {
    let first = &mut queue[keep];
    let second = &mut queue[gone];
    first.0.push_str(" & ");
    first.0.push_str(&second.0);
    if second.1 > first.1 {
        first.1 = second.1;
    }
    queue.remove(gone);
}

/// Works the waits out again from the front: the first person keeps their
/// wait, and everyone else is told `gap` minutes more than the person in
/// front of them.
pub fn restagger(queue: &mut [(String, u32)], gap: u32) {
    if queue.is_empty() {
        return;
    }
    let mut ahead = &mut queue[0];
    let mut i = 1;
    while i < queue.len() {
        let entry = &mut queue[i];
        entry.1 = ahead.1 + gap;
        ahead = entry;
        i += 1;
    }
}
