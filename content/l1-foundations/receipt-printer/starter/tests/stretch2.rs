use l1_receipt_printer::{format_weighed_line, weighed_price};

#[test]
fn whole_kilos_cost_the_price_per_kilo() {
    assert_eq!(weighed_price(1.0, 250), 250);
    assert_eq!(weighed_price(2.0, 250), 500);
    assert_eq!(weighed_price(0.0, 250), 0);
}

#[test]
fn part_pennies_round_down_below_half() {
    // 0.333 kg at 1.00 a kilo is 33.3 pence
    assert_eq!(weighed_price(0.333, 100), 33);
}

#[test]
fn half_a_penny_rounds_up() {
    // 0.5 kg at 1.99 a kilo is 99.5 pence
    assert_eq!(weighed_price(0.5, 199), 100);
}

#[test]
fn float_error_does_not_lose_a_penny() {
    // on paper these are exactly 115 and 57 pence; in an f64 they come out
    // a hair under
    assert_eq!(weighed_price(1.15, 100), 115);
    assert_eq!(weighed_price(0.57, 100), 57);
}

#[test]
fn weighed_line_shows_weight_to_three_decimal_places() {
    assert_eq!(
        format_weighed_line("Carrots", 1.15, 100),
        "Carrots 1.150kg         1.15"
    );
    assert_eq!(
        format_weighed_line("Apples", 0.4, 350),
        "Apples 0.400kg          1.40"
    );
}

#[test]
fn weighed_line_is_28_characters_wide() {
    assert_eq!(format_weighed_line("Leeks", 2.0, 250).len(), 28);
    assert_eq!(format_weighed_line("Grapes", 0.333, 100).len(), 28);
}
