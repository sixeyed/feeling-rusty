//! Showing a calculation, and taking back the last step of one.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch1;`.

use crate::Expr;

/// The calculation as the calculator's display writes it: `2 + 3`, with any
/// operand that is itself an operation in brackets, as in `(2 + 3) * 4`.
pub fn render(expr: &Expr) -> String {
    match *expr {
        Expr::Number(n) => n.to_string(),
        Expr::Add(left, right) => format!("{} + {}", operand(&left), operand(&right)),
        Expr::Sub(left, right) => format!("{} - {}", operand(&left), operand(&right)),
        Expr::Mul(left, right) => format!("{} * {}", operand(&left), operand(&right)),
        Expr::Div(left, right) => format!("{} / {}", operand(&left), operand(&right)),
    }
}

/// One side of an operation: a number as it is, anything else in brackets.
fn operand(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) => n.to_string(),
        _ => format!("({})", render(expr)),
    }
}

/// Takes back the last operation: `left op right` goes back to `left`, and
/// `right` is thrown away. A plain number has nothing to take back.
pub fn undo(expr: Expr) -> Expr {
    match expr {
        Expr::Number(n) => Expr::Number(n),
        Expr::Add(left, _) | Expr::Sub(left, _) | Expr::Mul(left, _) | Expr::Div(left, _) => {
            left.clone()
        }
    }
}
