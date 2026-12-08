Forno Rosso has a row of ovens and a queue of orders at the pass. Each oven bakes its own orders one after another, and the ovens shouldn't wait for each other: that's what having several is for. You're writing the kitchen's library, and every oven runs on a thread of its own. Time in the kitchen is counted in ticks: an order says how many ticks its pizza bakes for, as a number, and nothing in the library really waits.

<!-- stage: core -->
Every program you've written so far has run on one thread: one line after another, one call at a time. A thread is a second line of work in the same program, running alongside the first, with its own stack and the same heap. Here is one, adding up numbers while the code that started it carries on:

```rust
use std::thread;

let handle = thread::spawn(|| {
    let mut total: u64 = 0;
    for n in 1..=1000 {
        total += n;
    }
    total
});
// ... this thread can do other things here ...
let total = handle.join().unwrap(); // 500500
```

- `thread::spawn` takes a closure with no arguments, starts a new thread running it, and returns at once, without waiting for the closure to run.
- What it returns is a `JoinHandle<T>`, where `T` is what the closure returns: here a `JoinHandle<u64>`.
- `handle.join()` waits until that thread has finished and hands back the closure's value. It returns a `Result`, which is an `Err` only if the thread panicked; stretch 3 is about that case. Until then, `unwrap()` or `expect("...")` it.

Join every thread you start. When `main` returns, the program ends, and any thread still running is stopped part-way. If you drop a `JoinHandle` without joining it, the thread carries on by itself, and nothing can wait for it or get its value.

`thread::current()` gives the thread you're running on, and its `.id()` is a `ThreadId`, a value that compares equal only to the same thread's id. No two threads in a program ever get the same one.

The starter has the kitchen's types:

```rust
pub struct Order { pub pizza: String, pub ticks: u32 }      // Order::new("Funghi", 7)
pub struct Pizza { pub name: String, pub ready_at: u32 }
pub struct Batch { pub pizzas: Vec<Pizza>, pub baked_on: ThreadId }
```

and two functions to write:

```rust
pub fn bake(orders: Vec<Order>) -> Vec<Pizza>
pub fn fire_oven(orders: Vec<Order>) -> Batch
```

- `bake` is one oven at work, and runs on whatever thread calls it. The oven's clock starts at 0 and it bakes the orders in turn, one at a time, so each pizza is ready at the tick when its own baking time has passed after the pizza before it. Each `Pizza` takes its name from its order.
- An order with a baking time of 0 is a mistake on the docket, and `bake` panics on it with the message `"<pizza> has no baking time"`, for example `"Calzone has no baking time"`.
- `fire_oven` bakes the orders on a new thread, waits for it, and returns a `Batch`: the pizzas, and in `baked_on` the id of the thread they were baked on.

```rust
bake(vec![Order::new("Margherita", 6), Order::new("Funghi", 7), Order::new("Diavola", 5)])
// [Pizza { name: "Margherita", ready_at: 6 }, Pizza { name: "Funghi", ready_at: 13 },
//  Pizza { name: "Diavola", ready_at: 18 }]

let batch = fire_oven(vec![Order::new("Margherita", 6)]);
batch.baked_on == thread::current().id()   // false: another thread baked it
```

The tests compare `baked_on` with the id of their own thread, the one that called `fire_oven`, so it has to be read on the oven's thread, inside the closure. Add `use std::thread;` to the top of `src/lib.rs`; the starter imports only `ThreadId`.

The closure in `fire_oven` uses `orders`. Hand `orders` to `bake` inside it and the closure owns them: `bake` takes its `Vec` by value, so the compiler captures `orders` by value, as it did for the voucher closures in Sale day. Write something there that only reads `orders`, such as `orders.clone()`, and you'll get **E0373** "closure may outlive the current function, but it borrows `orders`, which is owned by the current function". That's stretch 1's subject; for now, give `bake` the `orders` themselves.

Return the `join()` without unwrapping it and you get **E0308** "mismatched types": "expected `Batch`, found `Result<Batch, Box<dyn Any + Send>>`". Its help suggests `.expect("REASON")`; take it, with a reason of your own.

<!-- stage: stretch1 -->
The kitchen doesn't want to stand and wait for an oven. Start one, carry on, and collect its tickets later. Add this struct, with `use std::thread::JoinHandle;` alongside your other imports:

```rust
#[derive(Debug)]
pub struct RunningOven {
    pub name: String,
    pub handle: JoinHandle<Vec<String>>,
}
```

and this function:

```rust
pub fn start_oven(name: String, orders: Vec<Order>) -> RunningOven
```

- `start_oven` starts a thread that bakes the orders and writes a ticket for each pizza, in order, and returns at once, without joining it.
- A ticket is `"<oven>: <pizza> ready at tick <ready_at>"`: `"Left: Funghi ready at tick 13"`.
- The `RunningOven` it returns has the oven's name and the thread's handle. Joining the handle gives the tickets.

```rust
let oven = start_oven(String::from("Left"), vec![Order::new("Margherita", 6), Order::new("Funghi", 7)]);
oven.name                    // "Left"
oven.handle.join().unwrap()  // ["Left: Margherita ready at tick 6", "Left: Funghi ready at tick 13"]
```

This time the closure only reads the oven's name, to write it into each ticket, and a closure borrows what it only reads. That fails with **E0373** "closure may outlive the current function, but it borrows `name`, which is owned by the current function", labelled "may outlive borrowed value `name`", with the note "function requires argument type to outlive `'static`". You met E0373 in Sale day, when `with_voucher` returned a closure that borrowed `min_spend`. If the same code puts `name` in the `RunningOven` too, there's an **E0505** with it, "cannot move out of `name` because it is borrowed": the same borrow, seen from the other end.

Here is why. `thread::spawn` is declared like this:

```rust
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
```

`FnOnce() -> T` is a closure that takes nothing and is called once, the trait you met in Sale day. `'static` is the bound a boxed trait object had in Spam filter, and it means the same here: the closure may not hold a borrow of anything that could go away while it's still around, so it must own what it uses. A thread can outlive the function that started it, and `start_oven`'s does: the function has returned, and `name` with it, while the oven bakes on. `Send` says the closure, and what it returns, can be handed to another thread. `String`, `Vec` and your structs can; the next challenge, Call centre, is about the types that can't.

E0373's help is "to force the closure to take ownership of `name` (and any other referenced variables), use the `move` keyword". Take it: `move` before the bars makes the closure capture everything it uses by value.

Then `name` belongs to the closure, and the line that puts it in the `RunningOven` fails with **E0382** "use of moved value: `name`", with the labels "value moved into closure here" and "value used here after move". The thread and the `RunningOven` both want the name, and a value has one owner. The help is "consider cloning the value before moving it into the closure", and it's right again: give the thread a copy of its own, made before the `spawn`, and keep the original for the struct. The help calls the copy `value`; you can do better.

<!-- stage: stretch2 -->
Now the whole kitchen: several ovens, each with its own orders.

```rust
pub fn bake_all(ovens: Vec<Vec<Order>>, ready: fn()) -> Vec<Batch>
```

- `ovens` has one `Vec<Order>` for each oven. Every oven bakes its orders on a thread of its own, as `fire_oven` did.
- No oven waits for another. All of the ovens are started before `bake_all` waits for any of them.
- The batches come back in the same order as `ovens`, whichever oven finishes first. No ovens gives an empty `Vec`; an oven with no orders gives a batch with no pizzas.
- Each oven's thread calls `ready()` once, before it bakes.

`ready` is a starting signal the tests use: pass it along to every oven. `fn()` is the type of a plain function that takes nothing and returns nothing, like `fn nothing() {}`. A closure that captures nothing can be passed as one too, so `bake_all(ovens, || {})` works. A `fn()` is `Copy`, like a number, so every thread can have a copy of its own. The closure that calls it needs `move`: without it, it borrows `ready`, and if you spawn inside a `for` loop you get E0373 again, "closure may outlive the current function, but it borrows `ready`, which is owned by the current function". If you spawn inside a `map` closure instead of a `for` loop, the same missing `move` shows up as **E0597** "`ready` does not live long enough", with "argument requires that `ready` is borrowed for `'static`"; the cure is the same `move`.

```rust
let batches = bake_all(
    vec![vec![Order::new("Margherita", 6)], vec![Order::new("Diavola", 5)]],
    || {},
);
batches[1].pizzas    // [Pizza { name: "Diavola", ready_at: 5 }]
```

One test checks that every oven is started before any is waited for. Its `ready` makes each oven's thread wait until all three ovens have called it, using a `std::sync::Barrier`, which holds threads back until a set number of them are waiting at it; it also records which thread called it. If `bake_all` waits for the first oven before starting the second, the first oven waits for ever for the other two. So the test runs `bake_all` on a thread of its own and waits two seconds for its answer. If there's none by then, it fails with "still waiting after 2 seconds for three ovens that each wait until all three are lit: is something deadlocked?" If `bake_all` panics instead, it fails at once with "the thread running three ovens that each wait until all three are lit panicked before answering", and the panic's own message is in the test's output. If the answer comes but `ready` wasn't called by each oven's thread, it fails with "ready should be called once by each oven's thread", or "ready should be called on the oven's own thread".

Whether the ovens' threads really bake at the same moment depends on the machine. With several cores, they can; with one, they take turns. Either way, none of them waits for another to finish.

<!-- stage: stretch3 -->
Sooner or later a docket comes through with no baking time, and `bake` panics. In `bake_all` you probably joined with `unwrap()` or `expect`, so the panic on the oven's thread becomes a panic in the caller too, and the whole service stops: "called `Result::unwrap()` on an `Err` value: Any { .. }", or your `expect` message followed by ": Any { .. }". One bad order shouldn't close the kitchen.

A panic unwinds only the thread it happens on: that thread's values are dropped, and the thread ends. The other ovens' threads carry on as if nothing happened. The thread that started it finds out when it calls `join`, which returns `Err` instead of the closure's value.

```rust
pub fn bake_all_safely(ovens: Vec<Vec<Order>>) -> Vec<Result<Batch, String>>
```

- As `bake_all` does, without `ready`: one thread per oven, all started before any is waited for, results in oven order.
- An oven whose thread finishes gives `Ok` with its batch.
- An oven whose thread panics gives `Err` with the panic's message, such as `"Calzone has no baking time"`. The pizzas it baked before that are lost with it.

```rust
bake_all_safely(vec![
    vec![Order::new("Margherita", 6)],
    vec![Order::new("Stromboli", 0), Order::new("Funghi", 7)],
])
// [Ok(Batch { .. }), Err("Stromboli has no baking time")]
```

The `Err` from `join` holds a `Box<dyn Any + Send>`: whatever the thread panicked with. A thread can panic with a value of any type (`std::panic::panic_any` takes one), so the payload's type isn't known, and `std::any::Any` is the trait for "a value of some type". `dyn Any` has a `downcast_ref` just like the one you used on `dyn Error` in Settings loader: `payload.downcast_ref::<String>()` is `Some(&String)` if the payload is a `String`, and `None` if it isn't. A `panic!` with a message built from values, like `bake`'s, carries a `String`. One with a fixed message, like `panic!("door stuck")`, carries a `&'static str`, which `downcast_ref::<&str>()` finds. If the payload is neither, any message of your own will do. `to_string()` on the payload doesn't work: **E0599** "the method `to_string` exists for struct `Box<dyn Any + Send>`, but its trait bounds were not satisfied", because there's no telling how to print a value of an unknown type.

Some of these tests make ovens panic on purpose, and Rust prints a message for each panic: "thread '<unnamed>' (...) panicked at src/lib.rs:...", then "Calzone has no baking time". The test runner keeps what a test prints to itself unless the test fails, so while these tests pass you won't see those lines. If one fails, its output shows the oven's panic as well as the test's own, and the oven's line is expected: it's the test's bad order doing its job.
