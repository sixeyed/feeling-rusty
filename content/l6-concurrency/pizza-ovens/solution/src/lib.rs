//! A pizzeria with several ovens. Each oven bakes its own orders, one after
//! another, on a thread of its own, and hands back what came out.
//!
//! Time in the kitchen is counted in ticks. An order says how many ticks its
//! pizza bakes for, and an oven's clock starts at 0.

use std::any::Any;
use std::thread::{self, JoinHandle, ThreadId};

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

/// An oven that has been started, with the handle of the thread baking in it.
/// Joining the handle gives the oven's tickets.
#[derive(Debug)]
pub struct RunningOven {
    pub name: String,
    pub handle: JoinHandle<Vec<String>>,
}

/// Bakes the orders one after another in a single oven, starting at tick 0.
/// Each pizza is ready once its own baking time has passed after the one
/// before it.
///
/// # Panics
///
/// If an order has no baking time.
pub fn bake(orders: Vec<Order>) -> Vec<Pizza> {
    let mut clock = 0;
    let mut pizzas = Vec::with_capacity(orders.len());
    for order in orders {
        if order.ticks == 0 {
            panic!("{} has no baking time", order.pizza);
        }
        clock += order.ticks;
        pizzas.push(Pizza {
            name: order.pizza,
            ready_at: clock,
        });
    }
    pizzas
}

/// Bakes one oven's orders on a new thread, and waits for it to finish.
pub fn fire_oven(orders: Vec<Order>) -> Batch {
    let handle = thread::spawn(|| Batch {
        pizzas: bake(orders),
        baked_on: thread::current().id(),
    });
    handle.join().expect("the oven's thread panicked")
}

/// Starts an oven on a new thread and returns at once. The thread bakes the
/// orders and writes a ticket for each pizza, naming the oven.
pub fn start_oven(name: String, orders: Vec<Order>) -> RunningOven {
    let label = name.clone();
    let handle = thread::spawn(move || {
        bake(orders)
            .iter()
            .map(|pizza| format!("{label}: {} ready at tick {}", pizza.name, pizza.ready_at))
            .collect()
    });
    RunningOven { name, handle }
}

/// Bakes every oven's orders at once, one thread per oven, and returns their
/// batches in oven order. Each oven's thread calls `ready` once before it
/// bakes.
pub fn bake_all(ovens: Vec<Vec<Order>>, ready: fn()) -> Vec<Batch> {
    let handles: Vec<JoinHandle<Batch>> = ovens
        .into_iter()
        .map(|orders| {
            thread::spawn(move || {
                ready();
                Batch {
                    pizzas: bake(orders),
                    baked_on: thread::current().id(),
                }
            })
        })
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().expect("an oven's thread panicked"))
        .collect()
}

/// Bakes every oven's orders at once, one thread per oven. An oven whose
/// thread panics gives `Err` with the panic's message; the others carry on.
pub fn bake_all_safely(ovens: Vec<Vec<Order>>) -> Vec<Result<Batch, String>> {
    let handles: Vec<JoinHandle<Batch>> = ovens
        .into_iter()
        .map(|orders| {
            thread::spawn(|| Batch {
                pizzas: bake(orders),
                baked_on: thread::current().id(),
            })
        })
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().map_err(panic_message))
        .collect()
}

/// The message a thread panicked with: the `String` or `&str` it was given.
fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else if let Some(message) = payload.downcast_ref::<&str>() {
        message.to_string()
    } else {
        String::from("the oven stopped for no reason it gave")
    }
}
