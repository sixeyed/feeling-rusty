//! The phrase book as a type of its own, which owns its entries.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch2;`.

use crate::translate;

/// A phrase book that owns its entries: `(english, french)` pairs, in the
/// order they were added.
#[derive(Debug, Default)]
pub struct PhraseBook {
    entries: Vec<(String, String)>,
}

impl PhraseBook {
    /// An empty phrase book.
    pub fn new() -> PhraseBook {
        PhraseBook::default()
    }

    /// Adds an entry after the ones already there.
    pub fn add(&mut self, english: &str, french: &str) {
        self.entries.push((english.to_string(), french.to_string()));
    }

    /// The French for an English word or phrase, borrowed from the book.
    pub fn lookup<'a>(&'a self, english: &'a str) -> Option<&'a str> {
        translate(&self.entries, english)
    }

    /// The first word of `sentence` that the book has no entry for, borrowed
    /// from the sentence.
    pub fn first_unknown<'a>(&'a self, sentence: &'a str) -> Option<&'a str> {
        sentence
            .split_whitespace()
            .find(|word| self.lookup(word).is_none())
    }
}
