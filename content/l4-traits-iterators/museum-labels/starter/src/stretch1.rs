//! Printed labels. A label is an item's display text in capitals.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch1;`.

use std::fmt;

use crate::{Case, Exhibit};

/// Something the label printer can print a label for.
pub trait Label {
    /// The printed label: the display text, in capitals.
    fn label(&self) -> String {
        self.to_string().to_uppercase()
    }
}

impl Label for Exhibit {}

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

// A specimen displays as its name and place: `Ammonite, found at Lyme Regis`.

impl Label for Specimen {}

/// A case of labelled items has a label of its own.
impl<T: Label> Label for Case<T> {}
