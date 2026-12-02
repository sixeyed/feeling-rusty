use l1_receipt_printer::format_receipt;

#[test]
fn prints_a_full_receipt() {
    let receipt = format_receipt(
        "CORNER SHOP",
        &[("Oat milk", 185), ("Bread", 120), ("Newspaper", 250)],
    );
    let expected = concat!(
        "======= CORNER SHOP ========\n",
        "Oat milk                1.85\n",
        "Bread                   1.20\n",
        "Newspaper               2.50\n",
        "----------------------------\n",
        "TOTAL                   5.55\n",
    );
    assert_eq!(receipt, expected);
}

#[test]
fn header_centres_the_shop_name_between_equals_signs() {
    let receipt = format_receipt("DELI", &[]);
    assert_eq!(receipt.lines().next(), Some("=========== DELI ==========="));
}

#[test]
fn header_puts_the_odd_equals_sign_on_the_right() {
    let receipt = format_receipt("Bob's", &[("Tea", 5)]);
    assert_eq!(receipt.lines().next(), Some("========== Bob's ==========="));
}

#[test]
fn empty_basket_still_has_header_rule_and_total() {
    let expected = concat!(
        "=========== DELI ===========\n",
        "----------------------------\n",
        "TOTAL                   0.00\n",
    );
    assert_eq!(format_receipt("DELI", &[]), expected);
}

#[test]
fn every_line_ends_with_a_newline() {
    let receipt = format_receipt("DELI", &[("Olives", 325), ("Feta", 280)]);
    assert!(receipt.ends_with("TOTAL                   6.05\n"));
    assert_eq!(receipt.matches('\n').count(), 5);
}

#[test]
fn every_line_is_28_characters_wide() {
    let receipt = format_receipt("CORNER SHOP", &[("Tea", 5), ("Espresso machine", 129_900)]);
    for line in receipt.lines() {
        assert_eq!(line.len(), 28, "line was {line:?}");
    }
}
