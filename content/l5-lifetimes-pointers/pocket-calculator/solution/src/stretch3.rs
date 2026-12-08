//! A calculation that is known to have an answer.

use std::ops::Deref;

use crate::stretch1::render;
use crate::{CalcError, Expr};

/// A calculation that has been worked out and has an answer, kept with that
/// answer. It can be read as the `Expr` inside it, but never changed, so the
/// answer always matches.
#[derive(Debug)]
pub struct Checked {
    expr: Expr,
    answer: i64,
}

impl Checked {
    /// Works `expr` out, and keeps it if it has an answer.
    pub fn new(expr: Expr) -> Result<Checked, CalcError> {
        let answer = expr.eval()?;
        Ok(Checked { expr, answer })
    }

    /// The answer, worked out once, when the calculation was checked.
    pub fn answer(&self) -> i64 {
        self.answer
    }
}

impl Deref for Checked {
    type Target = Expr;

    fn deref(&self) -> &Expr {
        &self.expr
    }
}

/// The screen after pressing `=`: the calculation, then its answer.
pub fn equals(checked: &Checked) -> String {
    format!("{} = {}", render(checked), checked.answer())
}

/// Whether there was anything to work out: false for a plain number.
pub fn has_working(checked: &Checked) -> bool {
    !matches!(**checked, Expr::Number(_))
}
