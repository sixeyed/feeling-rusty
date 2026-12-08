//! A joiner's cut list: lengths of timber in feet and inches.
//!
//! Lengths come off the cut list as they were written, so the same length can
//! turn up as `2 ft 0 in` or as `1 ft 12 in`. Arithmetic should always give
//! back a length with fewer than 12 inches, and comparing, hashing and
//! ordering should go by the whole length, however it was written.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign, Mul, Sub};

/// A length in feet and inches.
///
/// The fields are public, so a length can be written with more than 11
/// inches: `Length { feet: 1, inches: 12 }` is the same length as
/// `Length { feet: 2, inches: 0 }`.
#[derive(Debug, Clone, Copy)]
pub struct Length {
    pub feet: u32,
    pub inches: u32,
}

impl Length {
    /// The length `inches` inches long, in feet and fewer than 12 inches.
    pub fn from_inches(inches: u32) -> Length {
        Length {
            feet: inches / 12,
            inches: inches % 12,
        }
    }

    /// The whole length in inches.
    pub fn total_inches(self) -> u32 {
        self.feet * 12 + self.inches
    }
}

impl Add for Length {
    type Output = Length;

    fn add(self, rhs: Length) -> Length {
        Length {
            feet: self.feet + rhs.feet,
            inches: self.inches + rhs.inches,
        }
    }
}

/// The right-hand side must not be longer than the left: like any `u32`
/// subtraction that goes below zero, that panics in a debug build and wraps
/// around in a release build.
impl Sub for Length {
    type Output = Length;

    fn sub(self, rhs: Length) -> Length {
        Length {
            feet: self.feet - rhs.feet,
            inches: self.inches - rhs.inches,
        }
    }
}

impl Mul<u32> for Length {
    type Output = Length;

    fn mul(self, rhs: u32) -> Length {
        Length {
            feet: self.feet * rhs,
            inches: self.inches * rhs,
        }
    }
}

impl AddAssign for Length {
    fn add_assign(&mut self, rhs: Length) {
        self.feet += rhs.feet;
        self.inches += rhs.inches;
    }
}

impl PartialEq for Length {
    fn eq(&self, other: &Length) -> bool {
        self.feet == other.feet && self.inches == other.inches
    }
}

impl Eq for Length {}

impl Hash for Length {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.feet.hash(state);
        self.inches.hash(state);
    }
}

impl Ord for Length {
    fn cmp(&self, other: &Length) -> Ordering {
        if self.feet != other.feet {
            self.feet.cmp(&other.feet)
        } else {
            self.inches.cmp(&other.inches)
        }
    }
}

impl PartialOrd for Length {
    fn partial_cmp(&self, other: &Length) -> Option<Ordering> {
        (self.feet, self.inches).partial_cmp(&(other.feet, other.inches))
    }
}

/// All the cuts on the list, added up.
pub fn total(cuts: &[Length]) -> Length {
    let mut sum = Length { feet: 0, inches: 0 };
    for cut in cuts {
        sum += *cut;
    }
    sum
}

/// How many cuts on the list are `length` long.
pub fn how_many(cuts: &[Length], length: Length) -> usize {
    let mut count = 0;
    for cut in cuts {
        if *cut == length {
            count += 1;
        }
    }
    count
}

/// How many different lengths are on the list: one saw setting each.
pub fn saw_settings(cuts: &[Length]) -> usize {
    let mut lengths = HashSet::new();
    for cut in cuts {
        lengths.insert(*cut);
    }
    lengths.len()
}

/// How many cuts there are of each length, shortest first.
pub fn tally(cuts: &[Length]) -> BTreeMap<Length, u32> {
    let mut counts = BTreeMap::new();
    for cut in cuts {
        match counts.get_mut(cut) {
            Some(count) => *count += 1,
            None => {
                counts.insert(*cut, 1);
            }
        }
    }
    counts
}
