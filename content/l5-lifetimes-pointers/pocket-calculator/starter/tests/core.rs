use l5_pocket_calculator::{CalcError, Expr};

fn n(value: i64) -> Expr {
    Expr::Number(value)
}

#[test]
fn an_operation_holds_its_operands_in_boxes() {
    assert_eq!(n(42).eval(), Ok(42));
    assert_eq!(n(-7).eval(), Ok(-7));
    let five = Expr::Add(Box::new(n(2)), Box::new(n(3)));
    assert_eq!(five.eval(), Ok(5));
    let twenty = Expr::Mul(Box::new(five), Box::new(n(4)));
    assert_eq!(twenty.eval(), Ok(20));
}

#[test]
fn the_constructors_build_the_same_trees() {
    assert_eq!(
        Expr::sum(n(1), n(2)),
        Expr::Add(Box::new(n(1)), Box::new(n(2)))
    );
    assert_eq!(
        Expr::difference(n(1), n(2)),
        Expr::Sub(Box::new(n(1)), Box::new(n(2)))
    );
    assert_eq!(
        Expr::product(n(1), n(2)),
        Expr::Mul(Box::new(n(1)), Box::new(n(2)))
    );
    assert_eq!(
        Expr::quotient(n(1), n(2)),
        Expr::Div(Box::new(n(1)), Box::new(n(2)))
    );
}

#[test]
fn a_calculation_is_worked_out_from_the_inside() {
    // (12 - 2) * (7 / 2) - 40 / -4
    let calculation = Expr::difference(
        Expr::product(Expr::difference(n(12), n(2)), Expr::quotient(n(7), n(2))),
        Expr::quotient(n(40), n(-4)),
    );
    assert_eq!(calculation.eval(), Ok(40));
}

#[test]
fn dividing_by_zero_is_an_error_not_a_panic() {
    assert_eq!(
        Expr::quotient(n(1), n(0)).eval(),
        Err(CalcError::DivisionByZero)
    );
    let deep = Expr::sum(n(1), Expr::quotient(n(5), Expr::difference(n(3), n(3))));
    assert_eq!(deep.eval(), Err(CalcError::DivisionByZero));
}

#[test]
fn the_left_side_s_error_is_the_one_reported() {
    let left_divides_by_zero = Expr::sum(Expr::quotient(n(1), n(0)), Expr::sum(n(i64::MAX), n(1)));
    assert_eq!(left_divides_by_zero.eval(), Err(CalcError::DivisionByZero));
    let left_overflows = Expr::sum(Expr::sum(n(i64::MAX), n(1)), Expr::quotient(n(1), n(0)));
    assert_eq!(left_overflows.eval(), Err(CalcError::Overflow));
}

#[test]
fn a_result_too_big_for_an_i64_is_an_error() {
    assert_eq!(
        Expr::sum(n(i64::MAX), n(1)).eval(),
        Err(CalcError::Overflow)
    );
    assert_eq!(
        Expr::product(n(i64::MIN), n(-1)).eval(),
        Err(CalcError::Overflow)
    );
    assert_eq!(
        Expr::quotient(n(i64::MIN), n(-1)).eval(),
        Err(CalcError::Overflow)
    );
}

#[test]
fn a_long_chain_of_operations_works_out() {
    let mut total = n(0);
    for i in 1..=1000 {
        total = Expr::sum(total, n(i));
    }
    assert_eq!(total.eval(), Ok(500500));
}
