//! Labels for everything printable, and the notices pinned up round the
//! museum.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch3;`.

use std::fmt;

use crate::stretch1::Label;

/// A notice pinned up in a gallery, like `Gallery closed for cleaning`.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub text: String,
}

impl Notice {
    /// A notice with this text.
    pub fn new(text: &str) -> Notice {
        Notice {
            text: text.to_string(),
        }
    }
}

impl fmt::Display for Notice {
    /// The text, as written.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.text)
    }
}

impl Label for Notice {
    /// Notices are long, so their labels keep the text as written rather
    /// than shouting it in capitals.
    fn label(&self) -> String {
        self.to_string()
    }
}

// Every type that can be displayed gets a label: that impl goes here.
