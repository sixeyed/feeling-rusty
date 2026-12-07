//! Left luggage: the lockers at a railway station's left luggage office.
//!
//! The office started out storing only suitcases. A `Locker<T>` can now hold
//! one item of any type the office chooses.

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// A suitcase left at the office.
///
/// The weight comes first, so that suitcases compare by weight before owner.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Suitcase {
    pub weight_kg: u32,
    pub owner: String,
}

/// One locker. It holds at most one item, of type `T`.
#[derive(Debug)]
pub struct Locker<T> {
    number: u32,
    contents: Option<T>,
}

impl<T> Locker<T> {
    /// An empty locker with this number on the door.
    pub fn new(number: u32) -> Locker<T> {
        Locker {
            number,
            contents: None,
        }
    }

    /// The number on the door.
    pub fn number(&self) -> u32 {
        self.number
    }

    /// True if nothing is stored in the locker.
    pub fn is_empty(&self) -> bool {
        self.contents.is_none()
    }

    /// Puts `item` in the locker. If the locker is already in use, nothing
    /// changes and the item is handed back in the `Err`.
    pub fn store(&mut self, item: T) -> Result<(), T> {
        if self.contents.is_some() {
            return Err(item);
        }
        self.contents = Some(item);
        Ok(())
    }

    /// A look at what's inside, without taking it out.
    pub fn peek(&self) -> Option<&T> {
        // `as_ref` turns a borrowed `Option<T>` into an `Option<&T>`.
        self.contents.as_ref()
    }

    /// Takes the item out, leaving the locker empty.
    pub fn collect(&mut self) -> Option<T> {
        // `take` moves the value out of the `Option` and leaves `None` behind.
        self.contents.take()
    }
}

/// The number of the first empty locker in the row, or `None` if every
/// locker is in use.
pub fn first_free<T>(lockers: &[Locker<T>]) -> Option<u32> {
    for locker in lockers {
        if locker.is_empty() {
            return Some(locker.number());
        }
    }
    None
}
