<!-- stage: core -->
`bake` is a plain loop with a clock. `fire_oven` hands it to another thread and waits for the answer.

```rust
use std::thread::{self, ThreadId};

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

pub fn fire_oven(orders: Vec<Order>) -> Batch {
    let handle = thread::spawn(|| Batch {
        pizzas: bake(orders),
        baked_on: thread::current().id(),
    });
    handle.join().expect("the oven's thread panicked")
}
```

`bake` takes its orders by value, so `for order in orders` hands out each `Order` whole, and `order.pizza` moves into the `Pizza`: no name is copied.

In `fire_oven`, `spawn` returns as soon as the new thread exists, and the closure runs on that thread. It hands `orders` to `bake`, a move, so the compiler captures `orders` by value and the new thread owns the orders from then on. `thread::current().id()` runs inside the closure, on the oven's thread, so it records that thread's id. Read it in `fire_oven` itself, before or after the `spawn`, and it's the caller's id, which the tests catch.

`join` blocks the calling thread until the oven's thread has finished, then hands the `Batch` back by value: the thread built it, and ownership passes to whoever joins. Nothing is shared between the two threads while they run, so there is nothing for them to get wrong together.

Here the caller does nothing while it waits, so one thread would do the job as fast, and a little faster, since starting a thread costs time. The point of a second thread is what the caller can do in the meantime, which is the next two stages.

`expect` turns a panic on the oven's thread into a panic on the caller's, with the reason you gave and ": Any { .. }" after it, so a zero-tick order still stops `fire_oven`. Stretch 3 deals with that properly.

<!-- stage: stretch1 -->
The thread needs the name for its tickets, and the struct needs it too, so the thread gets a copy, made before the `spawn`:

```rust
use std::thread::{self, JoinHandle, ThreadId};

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
```

Without `move`, `format!` only reads `label`, so the closure would borrow it, and `spawn`'s `'static` bound refuses a closure that borrows a local variable. The reason is right there in the function: `start_oven` returns while the thread is still baking, and its local variables go with it. A borrowed `label` would point at nothing.

`move` makes the closure take everything it uses by value: `label` and `orders` both. `orders` would have been taken by value anyway, because `bake` consumes it, as in core. Then the inner `|pizza| ...` closure borrows `label` from the outer closure, which is fine: the outer closure owns it, and outlives the `map`.

The clone is the price of the name being in two places. It's one short `String` per oven, and it means the thread and the struct each own theirs.

E0373 appears even when the function joins before it returns. Write `bake(orders.clone())` in `fire_oven`'s closure and you get it there too, though `fire_oven` waits for the thread. `spawn` has no way to know the thread will be joined, so it asks for `'static` every time. Threads that may borrow because they are guaranteed to finish first are scoped threads, in Call centre.

Taking `name: &str` instead would be worse. `move` copies the reference into the closure, and the reference is still a borrow of the caller's string: **E0521** "borrowed data escapes outside of function". A thread has to own its data, and the signature taking a `String` says so.

<!-- stage: stretch2 -->
Start every oven, keep the handles, then join them, in order:

```rust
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
```

The tempting version is one loop that spawns an oven and joins it straight away. That compiles, and gives the right batches, but `join` waits for the oven to finish before the loop starts the next, so only one oven is ever baking: one thread at a time, plus the cost of starting each. The barrier test catches it: the first oven waits for two others that are never started, and `bake_all` waits for the first.

Collecting the handles first is what lets every oven run before anything waits. The first chain only starts threads, which takes no time to speak of; the second waits. Joining in order also settles the order of the results. If the second oven finishes before the first, its `Batch` waits in its thread's handle until the first has been joined, so the results come back in oven order however the threads finish.

The first `collect` is what makes this work: iterator chains are lazy, so if you chain the joining `map` straight onto the spawning one, with no `collect` between them, each thread is spawned only when the one before it has been joined, which is the one-loop version again.

`ready` is a `fn()`, which is `Copy`, so `move` gives each closure its own copy, and the outer closure can make another for the next oven. Two `for` loops, pushing into `Vec`s, are as good as the two chains.

<!-- stage: stretch3 -->
Starting the ovens is as before. Joining keeps each `Result` and turns the panic's payload into its message:

```rust
use std::any::Any;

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

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else if let Some(message) = payload.downcast_ref::<&str>() {
        message.to_string()
    } else {
        String::from("the oven stopped for no reason it gave")
    }
}
```

This closure needs no `move`: it uses nothing but `orders`, which `bake` consumes.

When `bake` panics, the oven's thread unwinds: each function on its stack is left at once, and the values it owns are dropped on the way, including the half-built `Vec<Pizza>`. Then the thread ends, and its panic is kept in its handle. Nothing else is touched. The other ovens never hear about it, and the calling thread only learns of it when it calls `join`. That's why the pizzas an oven baked before its bad order are gone: they were the thread's, and nothing was returned.

Panicking is the right way for `bake` to refuse a zero-tick docket only because a zero is a mistake, not something the kitchen expects. If bad dockets were part of the job, `bake` would return a `Result`, and the thread a `Result<Vec<Pizza>, String>`, with no unwinding at all. `join`'s `Err` is for what nobody planned for.

The payload is `Box<dyn Any + Send>` because a panic can carry any value. In practice it's nearly always a `String` from a formatted `panic!` or a `&'static str` from a fixed one, so those are the two worth asking for. `map_err` takes a function that turns the `Err` value into another, and `panic_message` is one, so it can be passed by name. `Box` derefs to the `dyn Any + Send` inside it, which is where `downcast_ref` lives.

One caution: a panic only unwinds with Rust's default setting. A program built with `panic = "abort"` in its profile stops the whole process at the first panic, and there's no `Err` to catch.
