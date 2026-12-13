use l8_loyalty_card::{Card, Price};

#[test]
fn a_new_card_starts_empty() {
    assert_eq!(Card::new().stamps(), 0);
}

#[test]
fn a_paid_drink_earns_a_stamp() {
    let mut card = Card::new();
    assert_eq!(card.buy(), Price::Paid);
    assert_eq!(card.stamps(), 1);
}

#[test]
fn the_drink_after_nine_stamps_is_free_and_clears_the_card() {
    let mut card = Card::new();
    for _ in 0..9 {
        assert_eq!(card.buy(), Price::Paid);
    }
    assert_eq!(card.buy(), Price::Free);
    assert_eq!(card.stamps(), 0);
}

#[test]
fn a_free_drink_earns_no_stamp() {
    let mut card = Card::new();
    for _ in 0..10 {
        card.buy();
    }
    assert_eq!(card.buy(), Price::Paid);
    assert_eq!(card.stamps(), 1);
}
