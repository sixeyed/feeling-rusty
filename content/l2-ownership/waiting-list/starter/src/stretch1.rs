//! Estimated waits. Entries are `(name, minutes)` pairs: who is waiting and
//! how many minutes they have been told to expect. Front of the queue first.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch1;`.

/// Nobody should be left waiting longer than `limit` minutes: every entry
/// with a longer wait than that moves to the front of the list. The people
/// who move keep their order among themselves, and so does everyone else.
/// Returns how many entries moved.
pub fn move_up(queue: &mut Vec<(String, u32)>, limit: u32) -> usize {
    let mut front = 0;
    let mut position = 0;
    for entry in queue.iter() {
        if entry.1 > limit {
            let moved = queue.remove(position);
            queue.insert(front, moved);
            front += 1;
        }
        position += 1;
    }
    front
}

/// Adds each of `arrivals` to the back of the list, each one told to expect
/// 10 minutes more than the person in front of them. Returns a notice
/// naming the person at the front and the new length of the list, like
/// `Asha is next of 5`.
///
/// The list must not be empty.
pub fn admit(queue: &mut Vec<(String, u32)>, arrivals: Vec<String>) -> String {
    let next = &queue[0];
    let mut wait = queue[queue.len() - 1].1;
    for name in arrivals {
        wait += 10;
        queue.push((name, wait));
    }
    format!("{} is next of {}", next.0, queue.len())
}

/// Nobody may be promised an earlier time than the person at `index`
/// unless they are ahead of them: everyone behind `index` with a shorter
/// wait is raised to match. Returns how many waits were raised.
pub fn no_overtaking(queue: &mut [(String, u32)], index: usize) -> usize {
    let ahead = &queue[index];
    let mut raised = 0;
    let mut i = index + 1;
    while i < queue.len() {
        if queue[i].1 < ahead.1 {
            queue[i].1 = ahead.1;
            raised += 1;
        }
        i += 1;
    }
    raised
}
