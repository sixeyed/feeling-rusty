//! The calculator's named memories, its paper tape, and its screen.

use std::fmt::Display;

use crate::Expr;

/// A number kept in one of the calculator's memories, under a name that
/// never changes once it's given.
pub struct Memory {
    name: Box<str>,
    value: i64,
}

impl Memory {
    /// A memory called `name`, holding `value`. The name is copied, once,
    /// into a box of its own.
    pub fn new(name: &str, value: i64) -> Memory {
        Memory {
            name: name.into(),
            value,
        }
    }

    /// The memory's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The number the memory holds.
    pub fn value(&self) -> i64 {
        self.value
    }
}

/// The paper tape: the answer to each calculation that has one, in order.
/// A calculation with no answer prints nothing.
pub fn tape(calculations: &[Expr]) -> Box<[i64]> {
    let mut printed = Vec::new();
    for calculation in calculations {
        if let Ok(answer) = calculation.eval() {
            printed.push(answer);
        }
    }
    printed.into_boxed_slice()
}

/// Anything printable, right-aligned on the calculator's twelve-character
/// screen. Works for unsized types too, such as `str` and `dyn Display`.
pub fn on_screen<T: Display + ?Sized>(value: &T) -> String {
    format!("{value:>12}")
}
