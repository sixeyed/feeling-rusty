use l6_pizza_ovens::{bake, bake_all_safely, Order};
use std::thread;

#[test]
fn ovens_that_bake_everything_give_ok() {
    let ovens = vec![
        vec![Order::new("Margherita", 6), Order::new("Funghi", 7)],
        vec![Order::new("Diavola", 5)],
    ];
    let results = bake_all_safely(ovens.clone());
    assert_eq!(results.len(), 2);
    for (result, orders) in results.into_iter().zip(ovens) {
        let batch = result.expect("this oven had nothing it couldn't bake");
        assert_eq!(batch.pizzas, bake(orders));
        assert_ne!(batch.baked_on, thread::current().id());
    }
}

#[test]
fn an_oven_that_panics_gives_err_with_the_panic_message() {
    // This oven's thread panics, on purpose, and Rust prints its message.
    // The test runner only shows that if the test fails.
    let results = bake_all_safely(vec![vec![
        Order::new("Marinara", 4),
        Order::new("Calzone", 0),
    ]]);
    assert_eq!(results, [Err(String::from("Calzone has no baking time"))]);
}

#[test]
fn the_other_ovens_carry_on_when_one_panics() {
    let ovens = vec![
        vec![Order::new("Margherita", 6)],
        vec![Order::new("Stromboli", 0), Order::new("Funghi", 7)],
        vec![Order::new("Diavola", 5), Order::new("Marinara", 4)],
    ];
    let results = bake_all_safely(ovens.clone());
    assert_eq!(results.len(), 3);
    assert_eq!(results[0].as_ref().unwrap().pizzas, bake(ovens[0].clone()));
    assert_eq!(
        results[1],
        Err(String::from("Stromboli has no baking time"))
    );
    assert_eq!(results[2].as_ref().unwrap().pizzas, bake(ovens[2].clone()));
}

#[test]
fn every_oven_can_fail_and_each_says_why() {
    let results = bake_all_safely(vec![
        vec![Order::new("Calzone", 0)],
        vec![Order::new("Funghi", 7), Order::new("Pizza Bianca", 0)],
    ]);
    assert_eq!(
        results,
        [
            Err(String::from("Calzone has no baking time")),
            Err(String::from("Pizza Bianca has no baking time"))
        ]
    );
}

#[test]
fn no_ovens_means_no_results() {
    assert!(bake_all_safely(Vec::new()).is_empty());
}
