use l5_pocket_calculator::stretch1::render;
use l5_pocket_calculator::stretch3::{equals, has_working, Checked};
use l5_pocket_calculator::{CalcError, Expr};

fn n(value: i64) -> Expr {
    Expr::Number(value)
}

#[test]
fn a_calculation_with_an_answer_is_checked() {
    let checked = Checked::new(Expr::product(n(6), n(7))).unwrap();
    assert_eq!(checked.answer(), 42);
}

#[test]
fn a_calculation_without_an_answer_is_refused() {
    let refused = Checked::new(Expr::quotient(n(1), n(0)));
    assert_eq!(refused.err(), Some(CalcError::DivisionByZero));
}

#[test]
fn the_methods_of_expr_work_on_a_checked_calculation() {
    let checked = Checked::new(Expr::sum(n(2), n(3))).unwrap();
    assert_eq!(checked.eval(), Ok(5));
}

#[test]
fn a_checked_calculation_goes_where_an_expr_is_borrowed() {
    let checked = Checked::new(Expr::product(Expr::sum(n(2), n(3)), n(4))).unwrap();
    assert_eq!(render(&checked), "(2 + 3) * 4");
}

#[test]
fn a_checked_calculation_dereferences_to_its_expr() {
    let checked = Checked::new(Expr::difference(n(9), n(4))).unwrap();
    assert_eq!(*checked, Expr::difference(n(9), n(4)));
    let inside: &Expr = &checked;
    assert_eq!(inside.eval(), Ok(5));
}

#[test]
fn equals_shows_the_calculation_and_its_answer() {
    let checked = Checked::new(Expr::quotient(Expr::sum(n(10), n(5)), n(3))).unwrap();
    assert_eq!(equals(&checked), "(10 + 5) / 3 = 5");
}

#[test]
fn a_plain_number_has_no_working() {
    assert!(!has_working(&Checked::new(n(8)).unwrap()));
    assert!(has_working(&Checked::new(Expr::sum(n(8), n(0))).unwrap()));
}
