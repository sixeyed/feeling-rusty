//! Rearranging the list. Entries are `(name, minutes)` pairs: who is waiting
//! and how many minutes they have been told to expect.

/// Two people agree to swap places. The names change position, and the
/// waits stay where they are: whoever is now at `a` gets the wait that
/// went with position `a`.
pub fn swap_places(queue: &mut [(String, u32)], a: usize, b: usize) {
    // Swap the whole entries, then put the two waits back where they were.
    queue.swap(a, b);
    let wait = queue[a].1;
    queue[a].1 = queue[b].1;
    queue[b].1 = wait;
}

/// The people at `keep` and `gone` turn out to be together and will be seen
/// together. The entry at `keep` gets both names, like `Asha & Ben`, and
/// the longer of the two waits. The entry at `gone` leaves the list.
///
/// `gone` is always further back in the list than `keep`.
pub fn merge(queue: &mut Vec<(String, u32)>, keep: usize, gone: usize) {
    let (name, wait) = queue.remove(gone);
    let first = &mut queue[keep];
    first.0.push_str(" & ");
    first.0.push_str(&name);
    if wait > first.1 {
        first.1 = wait;
    }
}

/// Works the waits out again from the front: the first person keeps their
/// wait, and everyone else is told `gap` minutes more than the person in
/// front of them.
pub fn restagger(queue: &mut [(String, u32)], gap: u32) {
    if queue.is_empty() {
        return;
    }
    let mut wait = queue[0].1;
    let mut i = 1;
    while i < queue.len() {
        wait += gap;
        queue[i].1 = wait;
        i += 1;
    }
}
