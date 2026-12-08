//! Labels for everything printable, and the notices pinned up round the
//! museum.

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

/// Anything that can be displayed can have a label: the trait's default
/// `label` does the work, so there's nothing to write in the block.
impl<T: fmt::Display> Label for T {}
