//! Museum labels: the label printer for a small museum's display cases.
//!
//! The printer used to handle one type, `Exhibit`. Someone has started
//! making `Case` generic so that it can hold anything, and this file no
//! longer compiles. The method bodies are right; the `impl` lines around
//! them are not.

use std::fmt;

/// One object on display: what it is and the year it was made.
#[derive(Debug, Clone, PartialEq)]
pub struct Exhibit {
    pub name: String,
    pub year: u32,
}

impl Exhibit {
    /// An exhibit with this name, made in this year.
    pub fn new(name: &str, year: u32) -> Exhibit {
        Exhibit {
            name: name.to_string(),
            year,
        }
    }
}

impl fmt::Display for Exhibit {
    /// The name and the year: `Brass sextant (1790)`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.year)
    }
}

/// A coin from the coin tray: what it was worth in pence, and the year it
/// was struck.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coin {
    pub pence: u32,
    pub year: u32,
}

// A coin displays as its value and year: `2p coin (1797)`.

/// A display case: a title, and the items in it in the order they went in.
pub struct Case<T> {
    title: String,
    items: Vec<T>,
}

impl Case<T> {
    /// An empty case with this title.
    pub fn new(title: &str) -> Case<T> {
        Case {
            title: title.to_string(),
            items: Vec::new(),
        }
    }

    /// Puts an item in the case, after the ones already there.
    pub fn add(&mut self, item: T) {
        self.items.push(item);
    }

    /// How many items are in the case.
    pub fn count(&self) -> usize {
        self.items.len()
    }
}

impl<T> Case<T> {
    /// Each item's label text, in the order the items went in.
    pub fn labels(&self) -> Vec<String> {
        let mut labels = Vec::new();
        for item in &self.items {
            labels.push(item.to_string());
        }
        labels
    }
}

impl<T> fmt::Display for Case<T> {
    /// The title, then the items in square brackets, separated by
    /// semicolons: `Navigation [Brass sextant (1790); Ship's compass (1820)]`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} [", self.title)?;
        let mut first = true;
        for item in &self.items {
            if !first {
                write!(f, "; ")?;
            }
            write!(f, "{item}")?;
            first = false;
        }
        write!(f, "]")
    }
}
