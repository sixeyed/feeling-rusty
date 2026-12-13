use l8_coffee_cart::{happy_hour, Drink, Order, OrderError, Size};

/// The price of the same drink, made at `size` outside happy hour.
fn usual_price(drink: Drink, size: Size) -> u32 {
    Order::builder()
        .drink(drink)
        .size(size)
        .name("Sam")
        .build()
        .unwrap()
        .price()
}

#[test]
fn happy_hour_makes_a_small_a_regular() {
    let order = happy_hour(Drink::Latte, Size::Small, "Sam").unwrap();
    assert_eq!(order.price(), usual_price(Drink::Latte, Size::Regular));
}

#[test]
fn happy_hour_makes_a_regular_a_large() {
    let order = happy_hour(Drink::Cappuccino, Size::Regular, "Sam").unwrap();
    assert_eq!(order.price(), usual_price(Drink::Cappuccino, Size::Large));
}

#[test]
fn happy_hour_leaves_a_large_large() {
    let order = happy_hour(Drink::Mocha, Size::Large, "Sam").unwrap();
    assert_eq!(order.price(), usual_price(Drink::Mocha, Size::Large));
}

#[test]
fn happy_hour_still_checks_the_order() {
    let order = happy_hour(Drink::Mocha, Size::Small, " ");
    assert_eq!(order.err(), Some(OrderError::NoName));
}
