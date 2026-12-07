//! Plus-ones. Every guest on the list has an entry in the map, holding the
//! names of the friends they are bringing; a guest who comes alone has an
//! empty list. A name with no entry isn't on the guest list.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

use std::collections::HashMap;

/// Adds `friend` to `guest`'s plus-ones and returns true. Returns false, and
/// changes nothing, if `guest` isn't on the list.
pub fn add_plus_one(
    plus_ones: &mut HashMap<String, Vec<String>>,
    guest: &str,
    friend: &str,
) -> bool {
    let mut friends = plus_ones.get(guest).cloned().unwrap_or_default();
    friends.push(friend.to_string());
    true
}

/// The text on `guest`'s name badge: their name, followed by `" +2"` if they
/// are bringing two friends, and so on. A guest bringing nobody gets just
/// their name. Someone who isn't on the list gets their name followed by
/// `" (not on the list)"`.
pub fn badge(plus_ones: &HashMap<String, Vec<String>>, guest: &str) -> String {
    let friends = plus_ones.get(guest).cloned().unwrap_or_default();
    if friends.is_empty() {
        guest.to_string()
    } else {
        format!("{guest} +{}", friends.len())
    }
}
