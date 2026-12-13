//! What the shop's website sees: whole orders quoted through `quote_order`,
//! which stays in `src/lib.rs`. These pass on the starter, and every
//! stage's tests include them, so the refactor can't change what the
//! shop quotes.

use l7_print_shop::quote_order;

#[test]
fn quotes_a_small_order_with_delivery() {
    assert_eq!(
        quote_order("2 posters"),
        Ok(String::from(
            "Posters x 2: £8.00\nDelivery: £4.95\nTotal: £12.95"
        ))
    );
}

#[test]
fn quotes_a_bigger_order_line_by_line_and_delivers_it_free() {
    assert_eq!(
        quote_order("\n  250 Flyers \n\n1000 business cards\n101 Business Card\n"),
        Ok(String::from(
            "Flyers x 250: £34.50\n\
             Business cards x 1000: £42.00 (saved £6.00)\n\
             Business cards x 101: £12.04\n\
             Delivery: free\n\
             Total: £88.54"
        ))
    );
}

#[test]
fn turns_down_an_order_it_cant_quote_and_says_why() {
    let why = |order: &str| quote_order(order).unwrap_err().to_string();
    assert_eq!(why(""), "the order has no jobs in it");
    assert_eq!(
        why("250"),
        "every line needs a number of copies and a product"
    );
    assert_eq!(
        why("2 posters\nlots flyers"),
        "\"lots\" isn't a number of copies"
    );
    assert_eq!(why("50 menus"), "the shop doesn't print menus");
    assert_eq!(why("0 flyers"), "a job needs at least one copy");
    assert_eq!(
        why("6000 flyers"),
        "the press can't run 6000 copies: the most is 5000"
    );
}
