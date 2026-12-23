Suds & Co. is a launderette on the high street, with a row of machines, a counter where customers buy a ticket for each load, and an attendant who keeps it all moving. A wash takes the best part of an hour, and nobody stands and watches one machine while the others sit idle. Over four stages you'll write the launderette in async Rust: one wash at a time, then two side by side, then a task for every load, and finally a shop that hands back each wash as it finishes and stops the rest at closing time.

This is the level's first challenge, and your first async code. It uses one crate, `tokio`, the most widely used async runtime for Rust. `Cargo.toml` already has it, with three features: `macros` for the attributes and macros, `rt` for the runtime that runs async code, and `time` for its clock. The `test-util` feature is added under `[dev-dependencies]`, so only the tests get it: it's what lets them pause the clock.

<!-- stage: core -->
Here's the launderette's data, all in the starter:

```rust
pub const CAPACITY_KG: u32 = 8;

pub enum Programme { Quick, Wool, Cotton, Towels }

pub struct Load {
    pub ticket: u32,
    pub programme: Programme,
    pub kilos: u32,
}

pub struct Washed {
    pub ticket: u32,
    pub started: Instant,     // tokio::time::Instant
    pub finished: Instant,
}

pub enum WashError {
    OffBalance { ticket: u32 },
}
```

**`async fn` and `.await`.** An `async fn` doesn't run when you call it. It gives back a *future*, a value that stands for the work, and the work happens when the future is *awaited* with `.await`. While it waits, on a timer or a network, an awaiting function gives its thread back so the runtime can get on with something else. `.await` only works inside an `async fn` or an `async` block. Here it is on a kettle:

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn boil(litres: u64) -> String {
    sleep(Duration::from_secs(90 * litres)).await;   // waits on tokio's clock
    "boiled".to_string()
}

async fn make_tea() -> String {
    let kettle = boil(1);      // nothing has happened yet: `kettle` is a future
    kettle.await               // now it boils, and this is the String
}
```

Something has to run the first future, and that's the *runtime*: in a program, `#[tokio::main(flavor = "current_thread")]` on an `async fn main` starts one (the walkthrough has more). This crate is a library, and in the tests `#[tokio::test]` does the same job, giving each test a runtime of its own, on one thread. The tests here say `#[tokio::test(start_paused = true)]`, which stops tokio's clock: whenever every task is waiting, tokio moves the clock straight on to the next timer, so a 40-minute wash finishes at once, and to the exact minute. The tests read that clock with `tokio::time::Instant`, so your `Washed` must be timed with `Instant::now()` from `tokio::time` too, and every wait must be `tokio::time::sleep`. `std::thread::sleep` would stop the whole thread for 40 real minutes: the tests don't fail with a message, they just stop answering, and the runner ends the stage when its 30-second time limit runs out.

Write these three, in `src/lib.rs`:

```rust
impl Programme {
    pub fn duration(self) -> Duration      // std::time::Duration
}

pub async fn wash(load: &Load) -> Result<Washed, WashError>
pub async fn wash_in_turn(loads: &[Load]) -> Vec<Result<Washed, WashError>>
```

- `duration` is 20 minutes for `Quick`, 30 for `Wool`, 40 for `Cotton` and 60 for `Towels`.
- `wash` first checks the load isn't empty: a load of 0 kilos panics with the message `ticket 7 is an empty load` (with its own ticket number), since the counter never sells a ticket for nothing. A load over `CAPACITY_KG` goes off balance halfway through: after half the programme's time it gives `Err(WashError::OffBalance { ticket })`. Any other load runs for the whole programme, and gives `Ok(Washed)` with its ticket, the moment it started and the moment it finished. It starts when it's first awaited, not when `wash` is called.
- `wash_in_turn` is one machine: it washes the loads in order, each starting when the one before it finishes, and gives back one result for each. A load that goes off balance doesn't stop the queue.

```rust
let opened = Instant::now();
let washed = wash(&Load { ticket: 1, programme: Programme::Cotton, kilos: 6 }).await?;
assert_eq!(opened.elapsed(), Duration::from_secs(40 * 60));
```

On the starter every test fails with a message such as "not yet implemented: how long does Quick take?". If you leave out an `.await`, the compiler warns "unused `Sleep` that must be used", with the note "futures do nothing unless you `.await` or poll them", and the timings come out at zero.

<!-- stage: stretch1 -->
A customer with two loads, whites and colours, wants them in two machines at once. Awaiting one wash and then the other takes the sum of their times. To wait on both together, tokio has two macros. They don't need the work to be on other threads: one function, on one task, waits on several futures at the same time, and gets on with whichever is ready.

**`tokio::join!`** takes any number of futures, runs them concurrently and gives back a tuple of their outputs once all of them have finished. **`tokio::try_join!`** is for futures that give back a `Result`, all with the same error type: it gives `Ok` with a tuple of the values if every one succeeds, and as soon as one gives an `Err`, it stops and gives back that error. The futures still running are dropped where they are, and a dropped future never runs again. In a kitchen:

```rust
async fn breakfast() -> (String, String) {
    tokio::join!(boil(1), toast(2))        // both at once: as long as the slower
}

async fn breakfast_or_bust() -> Result<(String, String), Burnt> {
    tokio::try_join!(fry_egg(), grill_bacon())   // the first Err ends it
}
```

Both macros go inside an `async fn` or block, and neither needs an `.await` after it: the macro does the awaiting.

Add these to `src/lib.rs`:

```rust
pub async fn wash_side_by_side(
    first: &Load,
    second: &Load,
) -> (Result<Washed, WashError>, Result<Washed, WashError>)

pub async fn wash_both(first: &Load, second: &Load) -> Result<(Washed, Washed), WashError>
```

- `wash_side_by_side` uses `tokio::join!` to run both washes at once on this one task, and waits for both, whatever happens to either. A Cotton load and a Quick one take 40 minutes, not 60.
- `wash_both` uses `tokio::try_join!` to run both at once, and if either goes off balance, it gives back that error straight away and stops the other wash. If both go off balance, the error is from whichever does so first.

The tests can't see which macro you used, only the timings: spawning tasks would pass them too, but this stage is about one task waiting on two futures, so use the macros. They time both functions on the paused clock, so two awaits one after the other show up as the sum of the times, and a `wash_both` that waits for the second wash before it reports the first's error shows up as the longer time.

<!-- stage: stretch2 -->
Concurrency on one task has a limit you can see in the macros: the number of futures is written in the code. And everything is in one place, so a wash that panics takes the function waiting on it down too. The attendant wants to start a machine for every load that comes in, and a broken machine shouldn't close the shop.

**Tasks.** `tokio::spawn(future)` hands a future to the runtime as a *task* of its own, and it starts running straight away, whether or not anyone awaits it. `spawn` gives back a `JoinHandle<T>`, where `T` is the future's output. Awaiting the handle waits for the task and gives `Result<T, JoinError>`: `Ok` with the output, or `Err` if the task didn't finish. Dropping a handle doesn't stop the task; it just means nobody hears the result.

```rust
let handle: JoinHandle<String> = tokio::spawn(async { boil(1).await });
// the kettle is already boiling here
let tea = handle.await?;   // Result<String, JoinError>
```

A task's future must be `Send + 'static`, and so must its output. `'static` because the task can outlive the function that spawned it, so it mustn't borrow anything from that function: it owns what it uses, moved in with an `async move` block. `Send` because a multi-thread runtime moves tasks between threads; Car wash comes back to that. With `loads: &[Load]`, `tokio::spawn(wash(load))` borrows a load from the caller's slice, and the compiler stops with **E0521** "borrowed data escapes outside of function", and "argument requires that `'1` must outlive `'static`". Clone the load into a local variable and spawn `wash(&load)`, and it's **E0597** "`load` does not live long enough": the borrow must be inside the task, of a value the task owns.

**When a task panics**, the runtime catches the panic and the task's `JoinHandle` gives `Err(JoinError)`. If the test for a crash fails, its output also shows the task's panic message, `ticket 7 is an empty load`; that panic is expected, and the test's own message after it says what went wrong. `error.is_panic()` says whether that's what happened, and `error.into_panic()` gives back what the task panicked with, as a `Box<dyn Any + Send>`. `Any` is `std::any::Any`, a trait object that can be asked whether it's a particular type. A panic's value is a `String` when its message was formatted with arguments, and a `&'static str` when it was a plain string literal:

```rust
let payload: Box<dyn Any + Send> = error.into_panic();
let text = match payload.downcast::<String>() {
    Ok(message) => *message,                   // Box<String> to String
    Err(payload) => /* not a String: try payload.downcast::<&'static str>() */,
};
```

Add a variant to `WashError`, and one function:

```rust
pub enum WashError {
    OffBalance { ticket: u32 },
    Crashed(String),      // the message the wash's task panicked with
}

pub async fn wash_on_tasks(loads: &[Load]) -> Vec<Result<Washed, WashError>>
```

- Every load is washed on a task of its own, and all of them start at once.
- The results come back in the order of `loads`, one for each.
- A wash that panics comes back as `Err(WashError::Crashed(message))`, where `message` is the text it panicked with, and the other washes carry on. An off-balance load is still `OffBalance`.

<!-- stage: stretch3 -->
`wash_on_tasks` waits for the loads in the order they came in, so a quick wash behind a long one sits in its machine until the long one is done. Customers want their washing as soon as it's ready, and at closing time the attendant switches off whatever is still going.

**`JoinSet`** (`tokio::task::JoinSet<T>`) is a collection of tasks that all give back a `T`:

- `JoinSet::new()` makes an empty one, and it implements `Default`.
- `set.spawn(future)` spawns a task into the set. The future has the same `Send + 'static` rules as `tokio::spawn`.
- `set.join_next().await` waits for whichever task finishes next and gives `Some(Result<T, JoinError>)`, or `None` at once if the set is empty. A task's result comes back only once, and is then gone from the set.
- `set.abort_all()` tells every task in the set to stop. A task that has already finished isn't affected, and its result still comes back from `join_next`. A stopped task doesn't leave the set either: `join_next` gives back an `Err` for it, for which `error.is_cancelled()` is `true`.
- Dropping a `JoinSet` aborts every task still in it.

```rust
let mut kitchen = JoinSet::new();
for litres in 1..=3 {
    kitchen.spawn(async move { boil(litres).await });
}
while let Some(done) = kitchen.join_next().await {
    println!("{}", done?);    // the one-litre kettle first
}
```

Write a `Launderette` that keeps its washes in a `JoinSet`. The field is private, so the tests see only what the methods do, not that a `JoinSet` is behind them; the stage asks for one all the same:

```rust
pub struct Launderette { /* a JoinSet */ }

impl Launderette {
    pub fn new() -> Launderette
    pub fn start(&mut self, load: Load)
    pub async fn next_finished(&mut self) -> Option<Result<Washed, WashError>>
    pub fn close(&mut self)
}
```

- `start` puts a load in a machine of its own, where it starts at once. The tests start as many loads as they like.
- `next_finished` waits for the next wash to finish and gives back its result, in the order they finish. A wash that panicked comes back as `Crashed`, as in stretch 2. A wash that was stopped at closing time never comes back: `next_finished` passes over it. Once there's nothing left, it gives `None`.
- `close` stops every wash that hasn't finished, and doesn't wait for anything. A wash that finished before closing but hasn't been collected yet still comes back from `next_finished`.

The tests wait for `next_finished` through a helper that gives up after four hours on tokio's clock and fails with a message, so a `next_finished` that waits for ever fails at once. After closing, they also count the tasks still alive on the runtime, with `tokio::runtime::Handle::current().metrics().num_alive_tasks()`, a minute later by tokio's clock: a wash that was left running in the background is still counted. Wait with `join_next`: a loop that checks `try_join_next` and yields never lets the paused clock move on, so the tests don't fail with a message, they just stop answering, and the runner ends the stage when its 30-second time limit runs out.
