use l6_pizza_ovens::{start_oven, Order, RunningOven};
use std::thread::JoinHandle;

#[test]
fn a_running_oven_keeps_its_name() {
    let oven: RunningOven = start_oven(String::from("Left"), vec![Order::new("Margherita", 6)]);
    assert_eq!(oven.name, "Left");
    oven.handle.join().unwrap();
}

#[test]
fn joining_the_oven_gives_a_ticket_for_each_pizza() {
    let oven = start_oven(
        String::from("Left"),
        vec![Order::new("Margherita", 6), Order::new("Funghi", 7)],
    );
    let handle: JoinHandle<Vec<String>> = oven.handle;
    assert_eq!(
        handle.join().unwrap(),
        [
            "Left: Margherita ready at tick 6",
            "Left: Funghi ready at tick 13"
        ]
    );
}

#[test]
fn an_oven_with_no_orders_writes_no_tickets() {
    let oven = start_oven(String::from("Wood-fired"), Vec::new());
    assert!(oven.handle.join().unwrap().is_empty());
}

#[test]
fn two_ovens_can_be_started_before_either_is_joined() {
    let left = start_oven(String::from("Left"), vec![Order::new("Diavola", 5)]);
    let right = start_oven(String::from("Right"), vec![Order::new("Marinara", 4)]);
    assert_eq!(
        right.handle.join().unwrap(),
        ["Right: Marinara ready at tick 4"]
    );
    assert_eq!(
        left.handle.join().unwrap(),
        ["Left: Diavola ready at tick 5"]
    );
}

#[test]
fn the_caller_can_keep_a_copy_of_the_orders() {
    let orders = vec![Order::new("Margherita", 6)];
    let oven = start_oven(String::from("Left"), orders.clone());
    oven.handle.join().unwrap();
    assert_eq!(orders[0].pizza, "Margherita");
}
