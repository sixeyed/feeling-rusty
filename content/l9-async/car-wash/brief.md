Spotless is the car wash behind the petrol station on Wakefield Road: a row of bays, a gantry that rolls over the car in bay 1, a receipt printer that takes its time, and a tablet on the forecourt where cars are booked in. Its booking system runs every booking as a tokio task, so the bays all work at once. Someone moved it over from an older, single-threaded version, and it doesn't build. Over four stages you'll get it building and then get it working, and each error is the lesson.

`Cargo.toml` already has what every stage needs: `tokio` with the `macros`, `rt`, `sync` and `time` features, and tokio's `test-util` for the paused clock in the tests.

**The tests.** As in the earlier challenges, the tests for the core and for stretches 1 and 3 run under `#[tokio::test(start_paused = true)]` and check times exactly. A Works wash takes 17 minutes and some tests run several washes one after another, so they wait for your code with a two-hour limit rather than an hour: if your code would wait for ever, the paused clock jumps straight to two hours and the test fails at once with "still waiting after two hours for ...", saying what it was waiting for. Stretch 2's tests run in real time, and its brief says how.

<!-- stage: core -->
`src/lib.rs` has the car wash's data and two functions:

```rust
pub enum Step { Soak, Foam, Brush, Rinse, Wax, Dry }
impl Step {
    pub fn duration(self) -> Duration            // 2, 3, 4, 2, 3 and 3 minutes
}

pub enum Programme { Quick, Standard, Works }
impl Programme {
    pub fn steps(self) -> Vec<Step>              // Quick: Soak, Rinse, Dry
    pub fn price(self) -> u32                    // in pence: 400, 700 and 1000
}

pub struct Booking { pub plate: String, pub programme: Programme }
impl Booking {
    pub fn new(plate: &str, programme: Programme) -> Booking
}

pub struct Receipt {
    pub plate: String,
    pub pence: u32,
    pub steps: Vec<Step>,          // the steps the car went through, in order
    pub started: Instant,          // tokio::time::Instant
    pub finished: Instant,
}

pub async fn wash(booking: Booking) -> Receipt
pub fn take_booking(booking: Booking) -> JoinHandle<Receipt>
```

- `wash` runs the programme's steps one after another, sleeping for each, and writes the receipt.
- `take_booking` sends the car to a bay of its own: it spawns the wash as a task, which starts at once, and returns the task's `JoinHandle`. Three cars booked together finish at their own times, side by side.

Everything in it is right except that it doesn't build. The first build stops with one error:

```text
error: future cannot be sent between threads safely
   --> src/lib.rs:126:18
    |
126 |     tokio::spawn(wash(booking))
    |                  ^^^^^^^^^^^^^ future returned by `wash` is not `Send`
    |
    = help: within `impl Future<Output = Receipt>`, the trait `Send` is not implemented for `Rc<Vec<Step>>`
note: future is not `Send` as this value is used across an await
   --> src/lib.rs:112:32
    |
110 |     let steps = Rc::new(booking.programme.steps());
    |         ----- has type `Rc<Vec<Step>>` which is not `Send`
111 |     for step in steps.iter() {
112 |         sleep(step.duration()).await;
    |                                ^^^^^ await occurs here, with `steps` maybe used later
note: required by a bound in `tokio::spawn`
```

It has no error code. It ends with `spawn`'s signature, which shows the bound the future doesn't meet:

```rust
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
```

Launderette said a task's future must be `Send` because a multi-thread runtime moves tasks between threads, and that Car wash would come back to it. A runtime is free to poll a task on one thread, park it at an `.await`, and poll it again later on another, so the whole future has to be safe to move. `spawn` asks that of every task, whichever runtime it's on. Call centre, in Level 6, showed which types aren't `Send`, and why.

The note names two places: a value, and an `.await`. Read them, and fix the code so that `take_booking` builds. The tests call `take_booking`, await what it returns, and check the receipts and their times on the paused clock.

<!-- stage: stretch1 -->
Each paid booking writes to the ledger, the day's takings, which every booking's task shares. The code is in `src/stretch1.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`:

```rust
pub mod stretch1;
```

Until you do, the stage's tests stop with **E0432** "unresolved import `l9_car_wash::stretch1`", labelled "could not find `stretch1` in `l9_car_wash`". Once you do, the whole library, core included, won't build until the module is fixed. It has:

```rust
pub const PRINTING: Duration     // a minute for each receipt
pub const SENDING: Duration      // five minutes to send the day's figures to head office

#[derive(Default)]
pub struct Ledger {
    pub paid: Vec<String>,       // the plates paid for, in order
    pub pence: u32,              // the total
}

pub struct DayReport { pub cars: usize, pub pence: u32 }

pub fn take_paid_booking(ledger: Arc<Mutex<Ledger>>, booking: Booking) -> JoinHandle<Receipt>
pub async fn cash_up(ledger: &Mutex<Ledger>) -> DayReport
```

`Arc` and `Mutex` are `std::sync`'s, as in Level 6.

- `take_paid_booking` washes the car on a task of its own. When the wash is done, the payment goes in the ledger and the receipt is printed, and the task ends once the printer has finished: a Quick wash's task takes eight minutes.
- `cash_up` takes the day's figures, starts a new, empty ledger, and sends the figures to head office, which takes five minutes. It returns the figures.

The first build stops here:

```text
error: future cannot be sent between threads safely
   --> src/stretch1.rs:37:5
    |
 37 | /     tokio::spawn(async move {
 38 | |         let receipt = wash(booking).await;
 39 | |         pay(&ledger, &receipt).await;
 40 | |         receipt
 41 | |     })
    | |______^ future created by async block is not `Send`
    |
    = help: within `{async block@src/stretch1.rs:37:18: 37:28}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, Ledger>`
note: future is not `Send` as this value is used across an await
   --> src/stretch1.rs:49:28
    |
 46 |     let mut book = ledger.lock().unwrap();
    |         -------- has type `std::sync::MutexGuard<'_, Ledger>` which is not `Send`
...
 49 |     print_receipt(receipt).await;
    |                            ^^^^^ await occurs here, with `mut book` maybe used later
note: required by a bound in `tokio::spawn`
```

A `std::sync::MutexGuard` isn't `Send`: a lock taken on one thread must be released on the same thread. Dropping the guard with `drop(book)` before the `.await` still gives the same error, and Clippy still reports it.

Not every lock across an await stops the build: only one in a future that has to be `Send`. For the rest there's Clippy. `src/lib.rs` starts with `#![deny(clippy::await_holding_lock)]`, and this stage has a `clippy` check, which runs `cargo clippy --all-targets -- -D warnings` once the tests pass. That lint reports a `std::sync` guard held across an `.await` as "this `MutexGuard` is held across an await point". The tests also look at the ledger with `try_lock` while the receipt is printing, and while the figures are on their way to head office, and fail with "the ledger was still locked while ..." if it's locked.

**An async lock.** tokio has its own `tokio::sync::Mutex`, whose `lock()` is a future: a task waiting for it gives its thread back, and its guard is `Send` and is meant to be held across an `.await`. It's the right lock when you must hold it while you wait, typically for a shared connection or device:

```rust
use tokio::sync::Mutex;

let modem = Arc::new(Mutex::new(Modem::dial()));
let mut line = modem.lock().await;       // waits without blocking the thread
line.send("AT+HANGUP").await;            // fine: the guard is meant for this
```

It costs more than the standard library's, and tokio's documentation prefers the standard one wherever the lock isn't held across an `.await`. Keep `std::sync::Mutex` here: the tests share the ledger with your code as an `Arc<std::sync::Mutex<Ledger>>`, so another kind of lock won't build against them.

<!-- stage: stretch2 -->
Bay 1 has the gantry, and its driver comes from the manufacturer. Add `pub mod stretch2;` to `src/lib.rs`; until you do, the tests stop with E0432 as before. `src/stretch2.rs` builds as it is, and has:

```rust
pub struct GantryLog { pub plate: String, pub steps: Vec<Step> }

pub struct Gantry                                   // the manufacturer's driver
impl Gantry {
    pub fn new(all_clear: impl FnMut(&str, Step) + Send + 'static) -> Gantry
    pub fn wash(&mut self, booking: &Booking) -> GantryLog
}

pub async fn wash_in_gantry(gantry: Gantry, booking: Booking) -> (Gantry, GantryLog)
```

- `Gantry::wash` is synchronous: before each step it calls `all_clear` with the plate and the step, and doesn't move until that returns. It blocks the thread it runs on until the car is done. Don't change it.
- `wash_in_gantry` washes the car in the gantry, and hands the gantry back with its log, so the next car can use it. Two gantries washing at once, from one task with `tokio::join!`, work side by side.

The tests give each gantry an `all_clear` that asks the attendant, an async task on the same runtime, and waits for the answer. These tests don't use `#[tokio::test]`. Each one builds a runtime with `tokio::runtime::Builder::new_current_thread()`, the flavour `#[tokio::test]` gives you, so the runtime has one thread for every task, the attendant's included. It runs that runtime on a thread of its own, and waits up to two real seconds for it. With the starter, every test fails after two seconds:

```text
still waiting after 2 seconds for a Quick wash in the gantry: the attendant never answered the gantry
```

**Blocking work.** `tokio::task::spawn_blocking(closure)` runs a synchronous closure on a thread from the runtime's pool for blocking work, and returns a `JoinHandle` for its result, which you await like a task's. The closure is `FnOnce() -> R + Send + 'static`, so it owns what it uses. Even a current-thread runtime starts extra threads for this. On a checksum that reads a big file with `std::fs`:

```rust
let path = backup.clone();
let sum = tokio::task::spawn_blocking(move || checksum(&path)).await?;   // Result<u64, JoinError>
```

Use it for `wash_in_gantry`. A thread of your own from `std::thread::spawn` isn't the lesson, and a test checks that the gantry ran on one of the runtime's threads. `tokio::task::block_in_place` is for multi-thread runtimes only. This crate doesn't turn on tokio's `rt-multi-thread` feature, so it doesn't exist here: rustc stops with **E0425** "cannot find function `block_in_place` in module `tokio::task`", labelled "not found in `tokio::task`", with a note that "the item is gated behind the `rt-multi-thread` feature".

<!-- stage: stretch3 -->
The forecourt's tablet books cars in, gives each a ticket, and keeps track of every car on the premises. Add `pub mod stretch3;` to `src/lib.rs`; until you do, the tests stop with E0432 as before. `src/stretch3.rs` builds as it is, and has:

```rust
pub struct Finished { pub ticket: u32, pub plate: String }

#[derive(Clone)]
pub struct CarWash                       // a handle: clones share one yard behind a tokio::sync::Mutex
impl CarWash {
    pub fn new() -> CarWash
    pub async fn wash(&self, booking: Booking) -> (u32, Receipt)
    pub async fn in_the_wash(&self) -> Vec<String>
    pub async fn finished(&self) -> Vec<Finished>
    pub async fn takings(&self) -> u32
}
```

- `wash` gives the car the next ticket (the first is 1), washes it with the core's `wash`, and then records it as finished and adds its price to the takings. It returns the ticket and the receipt.
- `in_the_wash` is the plates of the cars being washed now, in ticket order. `finished` is the cars that have been washed, in the order they finished, and `takings` is what they paid. None of them waits for a wash.

The tests book each car in on a task of its own, as the tablet does, and check the times on the paused clock. With the starter, a Quick wash booked a minute after a Works wash finishes at 24 minutes instead of 8:

```text
assertion `left == right` failed: the second car came in at 1 minute and its wash takes 7, so it shouldn't wait for the first
  left: 1440s
 right: 480s
```

and looking at the yard while a car is in the wash fails with "looking at the yard waited for the car in the wash to finish". Fix `wash`, so that every car is washed as soon as it's booked in, and the yard can be read at any time. A car counts as finished, and paid for, only once its wash is over: the tests check the takings while a car is still in the wash.
