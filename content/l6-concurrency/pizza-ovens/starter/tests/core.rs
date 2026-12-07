use l6_pizza_ovens::{bake, fire_oven, Order, Pizza};
use std::thread;

fn pizza(name: &str, ready_at: u32) -> Pizza {
    Pizza {
        name: name.to_string(),
        ready_at,
    }
}

#[test]
fn bake_takes_the_orders_in_turn_on_the_oven_clock() {
    let pizzas = bake(vec![
        Order::new("Margherita", 6),
        Order::new("Funghi", 7),
        Order::new("Diavola", 5),
    ]);
    assert_eq!(
        pizzas,
        [
            pizza("Margherita", 6),
            pizza("Funghi", 13),
            pizza("Diavola", 18)
        ]
    );
}

#[test]
fn bake_with_no_orders_bakes_nothing() {
    assert_eq!(bake(Vec::new()), []);
}

#[test]
#[should_panic(expected = "Calzone has no baking time")]
fn bake_refuses_an_order_with_no_baking_time() {
    bake(vec![Order::new("Marinara", 5), Order::new("Calzone", 0)]);
}

#[test]
fn fire_oven_hands_back_what_the_oven_baked() {
    let orders = vec![Order::new("Quattro Formaggi", 8), Order::new("Marinara", 4)];
    let batch = fire_oven(orders.clone());
    assert_eq!(batch.pizzas, bake(orders));
}

#[test]
fn fire_oven_bakes_on_a_thread_that_is_not_the_callers() {
    let batch = fire_oven(vec![Order::new("Margherita", 6)]);
    assert_ne!(
        batch.baked_on,
        thread::current().id(),
        "the pizzas were baked on the thread that called fire_oven"
    );
}

#[test]
fn every_firing_gets_a_new_thread() {
    let first = fire_oven(vec![Order::new("Margherita", 6)]);
    let second = fire_oven(vec![Order::new("Funghi", 7)]);
    assert_ne!(first.baked_on, second.baked_on);
}
