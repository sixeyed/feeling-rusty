//! Printed labels. A label is an item's display text in capitals, so only
//! something that can be displayed can have one.

use std::fmt;

/// Something the label printer can print a label for. Every `Label` is
/// also `Display`: that's what the label's text comes from.
pub trait Label: fmt::Display {
    /// The printed label: the display text, in capitals.
    fn label(&self) -> String {
        self.to_string().to_uppercase()
    }
}

/// A specimen from the natural history room: what it is, and where it was
/// found.
#[derive(Debug, Clone, PartialEq)]
pub struct Specimen {
    pub name: String,
    pub place: String,
}

impl Specimen {
    /// A specimen with this name, found at this place.
    pub fn new(name: &str, place: &str) -> Specimen {
        Specimen {
            name: name.to_string(),
            place: place.to_string(),
        }
    }
}

impl fmt::Display for Specimen {
    /// The name and the place: `Ammonite, found at Lyme Regis`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}, found at {}", self.name, self.place)
    }
}
