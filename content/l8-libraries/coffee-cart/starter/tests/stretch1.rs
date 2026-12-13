use l8_coffee_cart::{Drink, Milk, Order, OrderBuilder, OrderError, Size, Syrup};

/// The price of an order the test expects the builder to accept.
fn price_of(builder: OrderBuilder) -> u32 {
    builder.build().unwrap().price()
}

fn latte() -> OrderBuilder {
    Order::builder().drink(Drink::Latte).name("Sam")
}

#[test]
fn a_name_can_be_a_str_or_a_string() {
    let from_str = Order::builder().drink(Drink::Mocha).name("Sam").build();
    assert!(from_str.is_ok());

    let from_string = Order::builder()
        .drink(Drink::Mocha)
        .name(String::from("Ali"))
        .build();
    assert!(from_string.is_ok());

    let first = "Jo";
    let from_format = Order::builder()
        .drink(Drink::Mocha)
        .name(format!("{first} B."))
        .build();
    assert!(from_format.is_ok());

    let empty = Order::builder().drink(Drink::Mocha).name("").build();
    assert_eq!(empty.err(), Some(OrderError::NoName));
}

#[test]
fn plant_milks_cost_forty_pence_more() {
    assert_eq!(price_of(latte()), 330);
    assert_eq!(price_of(latte().milk(Milk::Whole)), 330);
    assert_eq!(price_of(latte().milk(Milk::Skimmed)), 330);
    assert_eq!(price_of(latte().milk(Milk::Oat)), 370);
    assert_eq!(price_of(latte().milk(Milk::Soya)), 370);
}

#[test]
fn syrups_can_come_as_an_array_a_vec_or_any_iterator() {
    let array = latte().syrups([Syrup::Vanilla, Syrup::Caramel]);
    assert_eq!(price_of(array), 390);

    let vec = latte().syrups(vec![Syrup::Hazelnut]);
    assert_eq!(price_of(vec), 360);

    let favourites = [Syrup::Caramel, Syrup::Hazelnut, Syrup::Vanilla];
    let iterator = latte().syrups(favourites.iter().copied());
    assert_eq!(price_of(iterator), 420);

    let none = latte().syrups(Vec::new());
    assert_eq!(price_of(none), 330);
}

#[test]
fn syrups_add_to_those_already_chosen() {
    let order = latte()
        .syrups([Syrup::Vanilla])
        .syrups([Syrup::Caramel, Syrup::Caramel]);
    assert_eq!(price_of(order), 420);
}

#[test]
fn a_full_order_adds_everything_up() {
    let order = Order::builder()
        .drink(Drink::FlatWhite)
        .size(Size::Large)
        .shots(3)
        .milk(Milk::Oat)
        .syrups([Syrup::Vanilla, Syrup::Hazelnut])
        .name("Morgan");
    assert_eq!(price_of(order), 580);
}
