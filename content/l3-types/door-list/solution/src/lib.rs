//! The door at a party: who is inside right now.
//!
//! Guests are known by name, and a name is either inside or it isn't.

use std::collections::HashSet;

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// The door: everyone who is inside the party right now.
#[derive(Debug, Default)]
pub struct Door {
    inside: HashSet<String>,
}

impl Door {
    /// A door with nobody inside yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Lets `name` in and returns true. If they are already inside, returns
    /// false and nothing changes.
    pub fn arrive(&mut self, name: &str) -> bool {
        self.inside.insert(name.to_string())
    }

    /// `name` goes home. Returns true if they were inside, and false, with
    /// nothing changed, if they weren't.
    pub fn leave(&mut self, name: &str) -> bool {
        self.inside.remove(name)
    }

    /// Whether `name` is inside right now.
    pub fn is_inside(&self, name: &str) -> bool {
        self.inside.contains(name)
    }

    /// How many people are inside right now.
    pub fn headcount(&self) -> usize {
        self.inside.len()
    }
}
