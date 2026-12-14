use l8_coffee_cart::{Drink, Milk, Order, OrderBuilder, Size, Syrup, UnknownDrink};

fn morgans_usual() -> Order {
    Order::builder()
        .drink(Drink::FlatWhite)
        .size(Size::Large)
        .shots(3)
        .milk(Milk::Oat)
        .syrups([Syrup::Vanilla, Syrup::Hazelnut])
        .name("Morgan")
        .build()
        .unwrap()
}

#[test]
fn orders_can_be_cloned_compared_and_debug_printed() {
    let order = morgans_usual();
    let copy = order.clone();
    assert_eq!(copy, order);
    assert_ne!(
        copy,
        Order::builder()
            .drink(Drink::Latte)
            .name("Morgan")
            .build()
            .unwrap()
    );

    let debug = format!("{order:?}");
    assert!(debug.contains("FlatWhite"), "{debug}");
    assert!(debug.contains("Morgan"), "{debug}");
}

#[test]
fn size_and_milk_have_defaults() {
    let size: Size = Default::default();
    assert_eq!(size, Size::Regular);
    let milk: Milk = Default::default();
    assert_eq!(milk, Milk::Whole);
}

#[test]
fn an_order_has_a_getter_for_each_choice() {
    let order = morgans_usual();
    assert_eq!(order.drink(), Drink::FlatWhite);
    assert_eq!(order.size(), Size::Large);
    assert_eq!(order.shots(), 3);
    assert_eq!(order.milk(), Milk::Oat);
    assert_eq!(order.syrups(), [Syrup::Vanilla, Syrup::Hazelnut]);
    let name: &str = order.name();
    assert_eq!(name, "Morgan");
}

#[test]
fn an_order_displays_as_its_ticket() {
    assert_eq!(
        format!("{}", morgans_usual()),
        "large flat white for Morgan"
    );
    let espresso = Order::builder()
        .drink(Drink::Espresso)
        .size(Size::Small)
        .name("Priya")
        .build()
        .unwrap();
    assert_eq!(espresso.to_string(), "small espresso for Priya");
}

#[test]
fn drinks_print_and_parse_by_name() {
    let board = [
        (Drink::Espresso, "espresso"),
        (Drink::Americano, "americano"),
        (Drink::Latte, "latte"),
        (Drink::Cappuccino, "cappuccino"),
        (Drink::FlatWhite, "flat white"),
        (Drink::Mocha, "mocha"),
    ];
    // as_str borrows the drink and gives back a name that lives for ever.
    let as_str: fn(&Drink) -> &'static str = Drink::as_str;
    for (drink, name) in board {
        assert_eq!(as_str(&drink), name);
        assert_eq!(format!("{drink}"), name);
        assert_eq!(name.parse::<Drink>(), Ok(drink));
    }
    assert_eq!("Flat White".parse::<Drink>(), Ok(Drink::FlatWhite));
    assert_eq!("MOCHA".parse::<Drink>(), Ok(Drink::Mocha));
}

#[test]
fn an_unknown_drink_is_an_error_naming_it() {
    assert_eq!(
        "tea".parse::<Drink>(),
        Err(UnknownDrink(String::from("tea")))
    );
    assert_eq!(
        "flatwhite".parse::<Drink>(),
        Err(UnknownDrink(String::from("flatwhite")))
    );
}

#[test]
fn into_builder_makes_the_same_again_with_changes() {
    // into_builder takes the order by value: the order becomes the builder.
    let into_builder: fn(Order) -> OrderBuilder = Order::into_builder;
    let smaller = into_builder(morgans_usual())
        .size(Size::Regular)
        .build()
        .unwrap();
    assert_eq!(smaller.size(), Size::Regular);
    assert_eq!(smaller.drink(), Drink::FlatWhite);
    assert_eq!(smaller.shots(), 3);
    assert_eq!(smaller.milk(), Milk::Oat);
    assert_eq!(smaller.syrups(), [Syrup::Vanilla, Syrup::Hazelnut]);
    assert_eq!(smaller.name(), "Morgan");
    assert_eq!(smaller.price(), 550);
}
