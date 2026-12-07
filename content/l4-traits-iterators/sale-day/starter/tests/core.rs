use l4_sale_day::{half_price, money_off, sale_total, savings};

/// A rule of the tests' own: knock a price down to the whole pound below.
fn to_the_pound(price: u32) -> u32 {
    price / 100 * 100
}

#[test]
fn half_price_rounds_any_half_penny_down() {
    assert_eq!(half_price(1000), 500);
    assert_eq!(half_price(999), 499);
    assert_eq!(half_price(1), 0);
}

#[test]
fn a_plain_function_can_be_the_rule() {
    assert_eq!(sale_total(&[1000, 999, 250], half_price), 500 + 499 + 125);
    assert_eq!(sale_total(&[1299, 450], to_the_pound), 1200 + 400);
}

#[test]
fn a_closure_can_use_a_value_from_where_it_was_written() {
    let most_we_charge = 1500;
    let prices = [1000, 2500, 1800];
    assert_eq!(
        sale_total(&prices, |price| price.min(most_we_charge)),
        1000 + 1500 + 1500
    );
    // The closure only borrowed it.
    assert_eq!(most_we_charge, 1500);
}

#[test]
fn a_rule_never_puts_a_price_up() {
    assert_eq!(sale_total(&[1000, 250], |price| price + 100), 1250);
    assert_eq!(sale_total(&[1000, 250], |_| 600), 600 + 250);
}

#[test]
fn an_empty_basket_costs_nothing() {
    assert_eq!(sale_total(&[], half_price), 0);
    assert_eq!(savings(&[], half_price), 0);
}

#[test]
fn savings_are_what_the_rule_takes_off() {
    assert_eq!(savings(&[1000, 2000], half_price), 1500);
    assert_eq!(savings(&[1299, 450], to_the_pound), 99 + 50);
    let pence_off = 300;
    assert_eq!(
        savings(&[1000, 200], |price| price.saturating_sub(pence_off)),
        300 + 200
    );
}

#[test]
fn money_off_takes_the_same_off_every_price_but_never_below_zero() {
    assert_eq!(money_off(&[1000, 250, 80], 100), 900 + 150);
    assert_eq!(money_off(&[1000, 250], 0), 1250);
    assert_eq!(money_off(&[1000, 250], 5000), 0);
}
