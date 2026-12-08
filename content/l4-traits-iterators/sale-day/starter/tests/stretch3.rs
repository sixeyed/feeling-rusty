use l4_sale_day::{
    both, checkout, half_price, percent_off, ring_up, sale_total, with_voucher, Voucher,
};

#[test]
fn with_voucher_takes_money_off_a_basket_that_reaches_the_minimum_spend() {
    let rule = with_voucher(Voucher::new("SAVE5", 500), 2000);
    assert_eq!(checkout(&[1500, 1000], rule), 2000);

    let rule = with_voucher(Voucher::new("SAVE5", 500), 2000);
    assert_eq!(checkout(&[1500, 500], rule), 1500);

    let rule = with_voucher(Voucher::new("BIGONE", 5000), 0);
    assert_eq!(checkout(&[1500, 1000], rule), 0);
}

#[test]
fn with_voucher_leaves_a_smaller_basket_alone() {
    let rule = with_voucher(Voucher::new("SAVE5", 500), 2000);
    assert_eq!(checkout(&[1500, 499], rule), 1999);
}

#[test]
fn percent_off_takes_a_percentage_and_rounds_the_discount_down() {
    assert_eq!(percent_off(10)(1000), 900);
    // 20% of 999 is 199.8, so 199 comes off.
    assert_eq!(percent_off(20)(999), 800);
    assert_eq!(percent_off(0)(1000), 1000);
    assert_eq!(percent_off(100)(1000), 0);
    assert_eq!(percent_off(150)(1000), 0);
}

#[test]
fn a_made_rule_can_be_used_again_and_again() {
    let tenth_off = percent_off(10);
    assert_eq!(tenth_off(1000), 900);
    assert_eq!(tenth_off(2000), 1800);
    assert_eq!(sale_total(&[1000, 2000], percent_off(25)), 750 + 1500);
    assert_eq!(ring_up(&[1000, 2000], percent_off(25)), vec![750, 1500]);
}

#[test]
fn both_applies_the_first_rule_then_the_second() {
    let flat = 100;
    let half_then_flat = both(percent_off(50), |price| price.saturating_sub(flat));
    let flat_then_half = both(|price| price.saturating_sub(flat), percent_off(50));
    assert_eq!(half_then_flat(1000), 400);
    assert_eq!(flat_then_half(1000), 450);
}

#[test]
fn both_takes_plain_functions_and_closures() {
    let pence_off = 200;
    let rule = both(half_price, |price| price.saturating_sub(pence_off));
    assert_eq!(rule(1000), 300);
    assert_eq!(rule(300), 0);
    assert_eq!(sale_total(&[1000, 2000], rule), 300 + 800);
}

#[test]
fn combined_rules_can_be_combined_again() {
    let rule = both(both(percent_off(10), half_price), |price| price + 1);
    // 1000, then 900, then 450, then 451.
    assert_eq!(rule(1000), 451);
    assert_eq!(checkout(&[600, 400], rule), 451);
}
