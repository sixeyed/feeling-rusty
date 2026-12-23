//! Methods the front desk added to the carousel while you were busy.
//!
//! None of them has an `unsafe` keyword in its signature, so any code in
//! the crate can call any of them.

use crate::Carousel;

impl<T> Carousel<T> {
    /// Whether every peg has a coat on it.
    pub fn is_full(&self) -> bool {
        self.len == self.capacity
    }

    /// How many pegs are free.
    pub fn free_pegs(&self) -> usize {
        self.capacity - self.len
    }

    /// Counts the pegs with a coat on them by looking at every peg, so the
    /// desk can check the count it keeps hasn't drifted.
    pub fn count_coats(&self) -> usize {
        (0..self.capacity)
            .filter(|&peg| {
                // SAFETY: `peg` is less than `capacity`, so `add` stays inside
                // the carousel's allocation, which is live until `drop`, and
                // every peg in it holds a valid `Option<T>`. We only read the
                // peg, through `&self`, so nothing is writing to it.
                unsafe { (*self.pegs.add(peg)).is_some() }
            })
            .count()
    }

    /// Sends the coat at the hatch round to the back of the queue, for a
    /// customer who isn't ready to collect it yet.
    pub fn pass_over(&mut self) {
        // Moving `front` on alone would leave the coat behind on a peg
        // outside the queue, and bring an empty peg into it. Move the coat.
        if let Some(coat) = self.hand_back() {
            let hung = self.hang(coat);
            debug_assert!(hung.is_ok(), "hand_back has just freed a peg");
        }
    }
}
