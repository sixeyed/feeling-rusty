//! Coat check: the cloakroom at the Lantern Rooms.
//!
//! A peg, and later a whole carousel of them, that keeps its coats behind a
//! raw pointer and still gives the rest of the program a safe interface.
//! Every block of code that needs the compiler to take our word for
//! something says, in a comment, why our word is good.

#![deny(
    clippy::undocumented_unsafe_blocks,
    clippy::missing_safety_doc,
    unsafe_op_in_unsafe_fn
)]

/// One peg behind the cloakroom desk, holding at most one coat.
///
/// The peg's `Option<T>` lives on the heap, and the peg keeps only a raw
/// pointer to it.
pub struct Peg<T> {
    coat: *mut Option<T>,
}

impl<T> Peg<T> {
    /// Makes an empty peg.
    pub fn new() -> Peg<T> {
        Peg {
            coat: Box::into_raw(Box::new(None)),
        }
    }

    /// Hangs `coat` on the peg, or hands it straight back in `Err` if the
    /// peg already has one.
    pub fn hang(&mut self, coat: T) -> Result<(), T> {
        let _ = coat;
        todo!("hang the coat on the peg at {:p}, if it's free", self.coat)
    }

    /// The coat on the peg, if there is one.
    pub fn coat(&self) -> Option<&T> {
        todo!("read the peg at {:p}", self.coat)
    }

    /// Takes the coat off the peg, leaving it empty.
    pub fn take(&mut self) -> Option<T> {
        todo!("take the coat off the peg at {:p}", self.coat)
    }
}

impl<T> Default for Peg<T> {
    fn default() -> Peg<T> {
        Peg::new()
    }
}
