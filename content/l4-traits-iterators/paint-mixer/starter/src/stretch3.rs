//! The colour chart: the shop's named colours, like `Harbour Blue`, kept in
//! a map from name to colour.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch3;`.

use std::collections::HashMap;

use crate::Rgb;

/// A colour's name on the chart.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Name(String);

impl Name {
    /// A name from any kind of text, with spaces at either end trimmed off.
    pub fn new<N>(name: N) -> Name {
        Name(name.as_ref().trim().to_string())
    }
}

/// The name as it's printed on a tin's label: all capitals.
pub fn tin_label<N>(name: N) -> String {
    name.as_ref().to_uppercase()
}

/// The shop's colour chart.
#[derive(Debug, Default)]
pub struct Chart {
    colours: HashMap<Name, Rgb>,
}

impl Chart {
    /// An empty chart.
    pub fn new() -> Chart {
        Chart {
            colours: HashMap::new(),
        }
    }

    /// Adds a named colour, replacing any colour already under that name.
    pub fn add<N>(&mut self, name: N, colour: Rgb) {
        self.colours.insert(Name::new(name), colour);
    }

    /// The colour with this name, or `None` if the chart doesn't have it.
    pub fn get(&self, name: &str) -> Option<Rgb> {
        // `copied` turns the map's `Option<&Rgb>` into an `Option<Rgb>`.
        self.colours.get(name).copied()
    }
}
