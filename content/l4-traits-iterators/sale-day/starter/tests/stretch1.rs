use l4_sale_day::{half_price, ring_up, three_for_two};

#[test]
fn ring_up_charges_each_price_in_basket_order() {
    assert_eq!(ring_up(&[1000, 999, 250], half_price), vec![500, 499, 125]);
    assert_eq!(ring_up(&[], half_price), Vec::<u32>::new());
}

#[test]
fn ring_up_never_puts_a_price_up() {
    assert_eq!(ring_up(&[1000, 250], |_| 600), vec![600, 250]);
}

#[test]
fn a_rule_can_count_the_items_it_has_seen() {
    // The first two items through the till are half price.
    let mut seen = 0;
    let receipt = ring_up(&[1000, 800, 600, 400], |price| {
        seen += 1;
        if seen <= 2 {
            half_price(price)
        } else {
            price
        }
    });
    assert_eq!(receipt, vec![500, 400, 600, 400]);
    assert_eq!(seen, 4);
}

#[test]
fn a_rule_can_keep_a_running_total() {
    // A quarter off everything, until the shop has given away 500p.
    let mut given_away = 0;
    let receipt = ring_up(&[1000, 1200, 1000], |price| {
        let off = (price / 4).min(500 - given_away);
        given_away += off;
        price - off
    });
    assert_eq!(receipt, vec![750, 950, 1000]);
    assert_eq!(given_away, 500);
}

#[test]
fn three_for_two_makes_every_third_item_free() {
    assert_eq!(
        three_for_two(&[300, 200, 500, 100, 400, 600]),
        vec![300, 200, 0, 100, 400, 0]
    );
}

#[test]
fn three_for_two_charges_everything_in_a_short_basket() {
    assert_eq!(three_for_two(&[300, 200]), vec![300, 200]);
    assert_eq!(three_for_two(&[]), Vec::<u32>::new());
}
