use l8_coffee_cart::{Drink, Order, OrderBuilder, OrderError, Size};

/// The price of an order the test expects the builder to accept.
fn price_of(builder: OrderBuilder) -> u32 {
    builder.build().unwrap().price()
}

#[test]
fn a_drink_with_nothing_else_chosen_is_a_regular_with_one_shot() {
    let order = Order::builder()
        .drink(Drink::Latte)
        .name(String::from("Sam"))
        .build();
    assert_eq!(order.unwrap().price(), 330);
}

#[test]
fn size_and_shots_change_the_price() {
    let espresso = Order::builder()
        .drink(Drink::Espresso)
        .size(Size::Small)
        .shots(2)
        .name(String::from("Priya"));
    assert_eq!(price_of(espresso), 270);

    let mocha = Order::builder()
        .name(String::from("Tom"))
        .shots(4)
        .size(Size::Large)
        .drink(Drink::Mocha);
    assert_eq!(price_of(mocha), 550);
}

#[test]
fn a_later_choice_replaces_an_earlier_one() {
    let order = Order::builder()
        .drink(Drink::Espresso)
        .size(Size::Small)
        .shots(3)
        .name(String::from("Ana"))
        .drink(Drink::Americano)
        .size(Size::Large)
        .shots(1)
        .name(String::from("Ana B."));
    assert_eq!(price_of(order), 320);
}

#[test]
fn every_drink_has_its_own_price() {
    let prices = [
        (Drink::Espresso, 250),
        (Drink::Americano, 290),
        (Drink::Latte, 330),
        (Drink::Cappuccino, 330),
        (Drink::FlatWhite, 350),
        (Drink::Mocha, 370),
    ];
    for (drink, pence) in prices {
        let order = Order::builder().drink(drink).name(String::from("Kit"));
        assert_eq!(price_of(order), pence, "a regular {drink:?}");
    }
}

#[test]
fn an_order_needs_a_drink_and_a_name() {
    let no_drink = Order::builder().name(String::from("Sam")).build();
    assert_eq!(no_drink.err(), Some(OrderError::NoDrink));

    let no_name = Order::builder().drink(Drink::Latte).build();
    assert_eq!(no_name.err(), Some(OrderError::NoName));

    let blank_name = Order::builder()
        .drink(Drink::Latte)
        .name(String::from("   "))
        .build();
    assert_eq!(blank_name.err(), Some(OrderError::NoName));

    let neither = Order::builder().build();
    assert_eq!(neither.err(), Some(OrderError::NoDrink));
}

#[test]
fn the_shots_must_fit_the_cup() {
    let cases = [
        (Size::Small, 3, 2),
        (Size::Regular, 4, 3),
        (Size::Large, 5, 4),
    ];
    for (size, asked, most) in cases {
        let order = Order::builder()
            .drink(Drink::Americano)
            .size(size)
            .shots(asked)
            .name(String::from("Lee"))
            .build();
        assert_eq!(
            order.err(),
            Some(OrderError::TooManyShots { asked, most }),
            "{asked} shots in a {size:?}"
        );
    }

    let none = Order::builder()
        .drink(Drink::Americano)
        .shots(0)
        .name(String::from("Lee"))
        .build();
    assert_eq!(none.err(), Some(OrderError::NoShots));

    let unnamed_and_empty = Order::builder().drink(Drink::Americano).shots(0).build();
    assert_eq!(unnamed_and_empty.err(), Some(OrderError::NoName));

    let full_large = Order::builder()
        .drink(Drink::Americano)
        .size(Size::Large)
        .shots(4)
        .name(String::from("Lee"));
    assert_eq!(price_of(full_large), 470);
}
