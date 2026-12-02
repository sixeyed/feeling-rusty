use l1_receipt_printer::{format_line, format_price};

#[test]
fn price_shows_pounds_and_pence() {
    assert_eq!(format_price(1250), "12.50");
    assert_eq!(format_price(185), "1.85");
}

#[test]
fn price_always_has_two_digits_of_pence() {
    assert_eq!(format_price(305), "3.05");
    assert_eq!(format_price(300), "3.00");
}

#[test]
fn price_under_a_pound_has_a_leading_zero() {
    assert_eq!(format_price(50), "0.50");
    assert_eq!(format_price(5), "0.05");
    assert_eq!(format_price(0), "0.00");
}

#[test]
fn price_copes_with_big_numbers() {
    assert_eq!(format_price(129_900), "1299.00");
}

#[test]
fn line_has_name_on_the_left_and_price_on_the_right() {
    assert_eq!(format_line("Oat milk", 185), "Oat milk                1.85");
    assert_eq!(format_line("Tea", 5), "Tea                     0.05");
}

#[test]
fn line_is_always_28_characters_wide() {
    assert_eq!(format_line("Bread", 120).len(), 28);
    assert_eq!(format_line("Espresso machine", 129_900).len(), 28);
    assert_eq!(format_line("", 0).len(), 28);
}

#[test]
fn line_with_wide_price_still_lines_up() {
    assert_eq!(
        format_line("Espresso machine", 129_900),
        "Espresso machine     1299.00"
    );
}
