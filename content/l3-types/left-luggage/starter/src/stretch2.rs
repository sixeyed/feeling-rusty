//! The counter: staff take an item and give the customer a ticket.
//!
//! A `Ticket<K, V>` pairs the code the customer is given, of type `K`, with
//! the item the office keeps, of type `V`.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch2;`.

/// One ticket: a code and the item it is for.
#[derive(Debug, PartialEq)]
pub struct Ticket<K, V> {
    code: K,
    item: V,
}

impl<K, V> Ticket<K, V> {
    /// A ticket for `item`, with the code `code`.
    pub fn new(code: K, item: V) -> Ticket<K, V> {
        Ticket { code, item }
    }

    /// The code the customer was given.
    pub fn code(&self) -> &K {
        &self.code
    }

    /// The item the ticket is for.
    pub fn item(&self) -> &V {
        &self.item
    }

    /// Splits the ticket into its code and its item, in that order.
    pub fn into_parts(self) -> (K, V) {
        (self.item, self.code)
    }

    /// The same item under a new code, which may be of a different type.
    pub fn relabel<C>(self, code: C) -> Ticket<K, V> {
        Ticket {
            code,
            item: self.item,
        }
    }
}

/// Hands over the item for `code`: the first ticket with that code is
/// removed and its item returned. `None`, and nothing removed, if no ticket
/// has that code.
pub fn claim<K: PartialEq, V>(tickets: &mut Vec<Ticket<K>>, code: &K) -> Option<V> {
    let mut i = 0;
    while i < tickets.len() {
        if tickets[i].code == *code {
            let ticket = tickets.remove(i);
            return Some(ticket.item);
        }
        i += 1;
    }
    None
}
