use l5_pocket_calculator::stretch1::{render, undo};
use l5_pocket_calculator::Expr;

fn n(value: i64) -> Expr {
    Expr::Number(value)
}

#[test]
fn a_number_is_written_as_it_is() {
    assert_eq!(render(&n(42)), "42");
    assert_eq!(render(&n(-3)), "-3");
}

#[test]
fn an_operation_is_written_with_its_sign() {
    assert_eq!(render(&Expr::sum(n(2), n(3))), "2 + 3");
    assert_eq!(render(&Expr::difference(n(2), n(-3))), "2 - -3");
    assert_eq!(render(&Expr::product(n(6), n(7))), "6 * 7");
    assert_eq!(render(&Expr::quotient(n(9), n(0))), "9 / 0");
}

#[test]
fn an_operand_that_is_an_operation_goes_in_brackets() {
    let calculation = Expr::product(Expr::sum(n(2), n(3)), n(4));
    assert_eq!(render(&calculation), "(2 + 3) * 4");
    let calculation = Expr::quotient(n(100), Expr::difference(n(8), Expr::product(n(2), n(3))));
    assert_eq!(render(&calculation), "100 / (8 - (2 * 3))");
}

#[test]
fn rendering_only_borrows_the_calculation() {
    let calculation = Expr::Add(Box::new(n(1)), Box::new(n(2)));
    let written = render(&calculation);
    assert_eq!(written, "1 + 2");
    assert_eq!(calculation.eval(), Ok(3));
}

#[test]
fn undo_takes_back_the_last_operation() {
    // keyed in as 2 + 3, then * 4
    let calculation = Expr::product(Expr::sum(n(2), n(3)), n(4));
    let taken_back = undo(calculation);
    assert_eq!(taken_back, Expr::sum(n(2), n(3)));
    assert_eq!(undo(taken_back), n(2));
}

#[test]
fn undo_leaves_a_plain_number_alone() {
    assert_eq!(undo(n(7)), n(7));
}

#[test]
fn undo_hands_back_the_left_side_whole() {
    let left = Expr::quotient(Expr::sum(n(10), n(5)), n(3));
    let calculation = Expr::Sub(Box::new(left), Box::new(n(1)));
    let taken_back = undo(calculation);
    assert_eq!(render(&taken_back), "(10 + 5) / 3");
    assert_eq!(taken_back.eval(), Ok(5));
}
