use l8_loyalty_card::{Card, Price, STAMPS_TO_FILL};

/// Buys `drinks` drinks on `card`, one at a time, and keeps what each cost.
fn buy_drinks(card: &mut Card, drinks: u32) -> Vec<Price> {
    (0..drinks).map(|_| card.buy()).collect()
}

#[test]
fn a_new_card_has_no_stamps() {
    assert_eq!(Card::new().stamps(), 0);
}

#[test]
fn each_paid_drink_adds_a_stamp() {
    let mut card = Card::new();
    assert_eq!(buy_drinks(&mut card, 3), [Price::Paid; 3]);
    assert_eq!(card.stamps(), 3);
}

#[test]
fn the_tenth_drink_is_free() {
    let mut card = Card::new();
    assert_eq!(buy_drinks(&mut card, 9), [Price::Paid; 9]);
    assert_eq!(card.stamps(), STAMPS_TO_FILL);
    assert_eq!(card.buy(), Price::Free);
}

#[test]
fn a_free_drink_clears_the_card() {
    let mut card = Card::new();
    buy_drinks(&mut card, 10);
    assert_eq!(card.stamps(), 0);
}

#[test]
fn a_free_drink_earns_no_stamp() {
    let mut card = Card::new();
    buy_drinks(&mut card, 10);
    assert_eq!(card.buy(), Price::Paid);
    assert_eq!(card.stamps(), 1);
}

#[test]
fn every_tenth_drink_is_free() {
    let mut card = Card::new();
    let prices = buy_drinks(&mut card, 30);
    for (number, price) in (1..).zip(prices) {
        let expected = if number % 10 == 0 {
            Price::Free
        } else {
            Price::Paid
        };
        assert_eq!(price, expected, "drink {number}");
    }
}
