//! A pizzeria with several ovens. Each oven bakes its own orders, one after
//! another, on a thread of its own, and hands back what came out.
//!
//! Time in the kitchen is counted in ticks. An order says how many ticks its
//! pizza bakes for, and an oven's clock starts at 0.

use std::thread::ThreadId;

/// One pizza on the docket, and how many ticks it bakes for.
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    pub pizza: String,
    pub ticks: u32,
}

impl Order {
    pub fn new(pizza: &str, ticks: u32) -> Order {
        Order {
            pizza: pizza.to_string(),
            ticks,
        }
    }
}

/// A pizza out of the oven, and the tick on the oven's clock it came out on.
#[derive(Debug, Clone, PartialEq)]
pub struct Pizza {
    pub name: String,
    pub ready_at: u32,
}

/// Everything one oven baked, and the thread it was baked on.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub pizzas: Vec<Pizza>,
    pub baked_on: ThreadId,
}

/// Bakes the orders one after another in a single oven, starting at tick 0.
/// Each pizza is ready once its own baking time has passed after the one
/// before it.
///
/// # Panics
///
/// If an order has no baking time.
pub fn bake(orders: Vec<Order>) -> Vec<Pizza> {
    todo!("bake {orders:?} one after another on the oven's clock")
}

/// Bakes one oven's orders on a new thread, and waits for it to finish.
pub fn fire_oven(orders: Vec<Order>) -> Batch {
    todo!("bake {orders:?} on a new thread and bring back the batch")
}
