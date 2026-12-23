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

use std::ptr;

mod lost_property;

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
        // SAFETY: `self.coat` came from `Box::into_raw` in `new` and is only
        // freed in `drop`, so it points to a live `Option<T>`. We have
        // `&mut self`, so no other reference to it exists while this one does.
        let peg = unsafe { &mut *self.coat };
        if peg.is_some() {
            return Err(coat);
        }
        *peg = Some(coat);
        Ok(())
    }

    /// The coat on the peg, if there is one.
    pub fn coat(&self) -> Option<&T> {
        // SAFETY: `self.coat` points to the live `Option<T>` that `new` boxed.
        // The reference we return borrows `self`, so nothing can change or
        // free the peg while it's in use.
        unsafe { (*self.coat).as_ref() }
    }

    /// Takes the coat off the peg, leaving it empty.
    pub fn take(&mut self) -> Option<T> {
        // SAFETY: `self.coat` points to the live `Option<T>` that `new` boxed,
        // and `&mut self` means nothing else is looking at it.
        unsafe { (*self.coat).take() }
    }
}

impl<T> Default for Peg<T> {
    fn default() -> Peg<T> {
        Peg::new()
    }
}

impl<T> Drop for Peg<T> {
    fn drop(&mut self) {
        // SAFETY: `self.coat` came from `Box::into_raw` and this is the only
        // place it's turned back into a `Box`, so the box is freed exactly
        // once. Dropping the box drops the coat on the peg, if any.
        drop(unsafe { Box::from_raw(self.coat) });
    }
}

/// A carousel of pegs: coats go on at the back of the queue and come off at
/// the hatch, oldest first, going round and round a fixed ring of pegs.
///
/// # Invariants
///
/// - `pegs` points to the first of `capacity` `Option<T>`s, all in one
///   allocation made by `Box::into_raw` in `new` and freed only in `drop`.
///   `capacity` is at least 1.
/// - `front` is less than `capacity`, and `len` is at most `capacity`.
/// - The `len` pegs starting at `front`, going round past the last peg to
///   the first, hold `Some`. Every other peg holds `None`.
pub struct Carousel<T> {
    pegs: *mut Option<T>,
    capacity: usize,
    front: usize,
    len: usize,
}

impl<T> Carousel<T> {
    /// Makes a carousel of `capacity` empty pegs.
    ///
    /// # Panics
    ///
    /// Panics if `capacity` is 0.
    pub fn new(capacity: usize) -> Carousel<T> {
        assert!(capacity > 0, "a carousel needs at least one peg");
        let pegs: Box<[Option<T>]> = (0..capacity).map(|_| None).collect();
        Carousel {
            pegs: Box::into_raw(pegs).cast::<Option<T>>(),
            capacity,
            front: 0,
            len: 0,
        }
    }

    /// How many pegs the carousel has.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// How many coats are hanging.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether no coats are hanging.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The peg `position` places behind the hatch, going round the ring.
    fn peg(&self, position: usize) -> *mut Option<T> {
        let index = (self.front + position) % self.capacity;
        // SAFETY: `index` is less than `capacity`, so the pointer stays inside
        // the allocation of `capacity` pegs that `pegs` points into.
        unsafe { self.pegs.add(index) }
    }

    /// Hangs `coat` at the back of the queue, or hands it straight back in
    /// `Err` if every peg is taken.
    pub fn hang(&mut self, coat: T) -> Result<(), T> {
        if self.len == self.capacity {
            return Err(coat);
        }
        // SAFETY: we've just checked the carousel isn't full.
        unsafe { self.hang_unchecked(coat) };
        Ok(())
    }

    /// Hangs `coat` at the back of the queue without checking for room.
    ///
    /// # Safety
    ///
    /// The carousel must not be full: `self.len()` must be less than
    /// `self.capacity()`. On a full carousel this writes over the coat at
    /// the hatch without dropping it, and the count goes past the number of
    /// pegs.
    pub unsafe fn hang_unchecked(&mut self, coat: T) {
        let peg = self.peg(self.len);
        // SAFETY: `peg` is inside the allocation. The caller promised the
        // carousel isn't full, so the peg just behind the queue is not in the
        // queue, and by the invariant it holds `None`: `write` not dropping
        // the old value loses nothing.
        unsafe { peg.write(Some(coat)) };
        self.len += 1;
    }

    /// Hands back the coat at the hatch, the one that has been hanging the
    /// longest, or `None` if there are no coats.
    pub fn hand_back(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let peg = self.peg(0);
        // SAFETY: `peg` is an aligned pointer inside the allocation, every peg
        // holds a valid `Option<T>` (the invariant), and nothing else is using
        // it while we have `&mut self`. `read` copies the coat out and leaves the
        // same bits on the peg; the `write` straight after puts `None` there
        // without dropping those bits, so the coat has exactly one owner, the
        // caller.
        let coat = unsafe {
            let coat = peg.read();
            peg.write(None);
            coat
        };
        self.front = (self.front + 1) % self.capacity;
        self.len -= 1;
        coat
    }

    /// The coat at the hatch, if there is one.
    pub fn front(&self) -> Option<&T> {
        self.get(0)
    }

    /// The coat `position` places behind the hatch, where 0 is the next to
    /// go, or `None` if fewer than `position + 1` coats are hanging.
    pub fn get(&self, position: usize) -> Option<&T> {
        if position < self.len {
            // SAFETY: we've just checked `position` is less than `len`.
            Some(unsafe { self.get_unchecked(position) })
        } else {
            None
        }
    }

    /// The coat `position` places behind the hatch, without checking that
    /// there is one.
    ///
    /// # Safety
    ///
    /// `position` must be less than `self.len()`.
    pub unsafe fn get_unchecked(&self, position: usize) -> &T {
        // SAFETY: `self.peg` gives an aligned pointer inside the allocation,
        // and by the invariant every peg there holds a valid `Option<T>`. The
        // reference borrows `self`, so nothing can write to the peg or free it
        // while the reference lives.
        let peg = unsafe { &*self.peg(position) };
        // SAFETY: the caller promised `position` is less than `len`, so the
        // peg is in the queue, and by the invariant it holds `Some`.
        unsafe { peg.as_ref().unwrap_unchecked() }
    }
}

impl<T> Drop for Carousel<T> {
    fn drop(&mut self) {
        let pegs = ptr::slice_from_raw_parts_mut(self.pegs, self.capacity);
        // SAFETY: `pegs` and `capacity` are the pointer and length that
        // `Box::into_raw` gave us in `new`, and this is the only place they're
        // made back into a box, so it's freed once. Dropping the box drops
        // every peg: the coats still hanging are dropped with it.
        drop(unsafe { Box::from_raw(pegs) });
    }
}
