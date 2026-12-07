//! Pocket calculator: the sums a pocket calculator works out, held as trees.
//!
//! A calculation is an [`Expr`]: a number, or an operation on two smaller
//! calculations. Nothing here parses text; trees are built in code. The code
//! is right, except that the type can't be compiled as it's written.

/// A calculation: a number, or an operation on two calculations.
#[derive(Debug, PartialEq)]
pub enum Expr {
    Number(i64),
    Add(Expr, Expr),
    Sub(Expr, Expr),
    Mul(Expr, Expr),
    Div(Expr, Expr),
}

/// Why a calculation has no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcError {
    /// Something was divided by zero.
    DivisionByZero,
    /// A result was too big, or too far below zero, for an `i64`.
    Overflow,
}

impl Expr {
    /// `left + right`.
    pub fn sum(left: Expr, right: Expr) -> Expr {
        Expr::Add(left, right)
    }

    /// `left - right`.
    pub fn difference(left: Expr, right: Expr) -> Expr {
        Expr::Sub(left, right)
    }

    /// `left * right`.
    pub fn product(left: Expr, right: Expr) -> Expr {
        Expr::Mul(left, right)
    }

    /// `left / right`, rounding towards zero.
    pub fn quotient(left: Expr, right: Expr) -> Expr {
        Expr::Div(left, right)
    }

    /// Works the calculation out. The left operand is worked out before the
    /// right, so if both have no answer, the left one's error is the one
    /// returned.
    pub fn eval(&self) -> Result<i64, CalcError> {
        match self {
            Expr::Number(n) => Ok(*n),
            Expr::Add(left, right) => left
                .eval()?
                .checked_add(right.eval()?)
                .ok_or(CalcError::Overflow),
            Expr::Sub(left, right) => left
                .eval()?
                .checked_sub(right.eval()?)
                .ok_or(CalcError::Overflow),
            Expr::Mul(left, right) => left
                .eval()?
                .checked_mul(right.eval()?)
                .ok_or(CalcError::Overflow),
            Expr::Div(left, right) => {
                let dividend = left.eval()?;
                let divisor = right.eval()?;
                if divisor == 0 {
                    return Err(CalcError::DivisionByZero);
                }
                dividend.checked_div(divisor).ok_or(CalcError::Overflow)
            }
        }
    }
}
