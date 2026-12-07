//! Museum labels: the label printer for a small museum's display cases.
//!
//! A `Case` holds items of any type. Storing and counting them asks nothing
//! of the items, but listing their labels and showing the case on screen
//! need the items to be printable, so those only exist when the items
//! implement `Display`.

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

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

impl fmt::Display for Coin {
    /// The value and the year: `2p coin (1797)`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}p coin ({})", self.pence, self.year)
    }
}

/// A display case: a title, and the items in it in the order they went in.
pub struct Case<T> {
    title: String,
    items: Vec<T>,
}

impl<T> Case<T> {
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

impl<T: fmt::Display> Case<T> {
    /// Each item's label text, in the order the items went in.
    pub fn labels(&self) -> Vec<String> {
        let mut labels = Vec::new();
        for item in &self.items {
            labels.push(item.to_string());
        }
        labels
    }
}

impl<T: fmt::Display> fmt::Display for Case<T> {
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
