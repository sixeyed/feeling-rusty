Taxis queue on the rank outside Sowerby Bridge station, and a small async library dispatches them: customers wait for a taxi, some cancel, and bookings come in by phone. It nearly works. Customers wait for ever, a cancel is only noticed when a taxi turns up, and every so often a booking vanishes. Over four stages you'll fix it with the tools tokio gives you for waiting on more than one thing: a time limit, `select!`, and a token that tells tasks to stop. The tests are right; the code is wrong.

`Cargo.toml` already has what every stage needs: `tokio` with the `macros`, `rt`, `sync` and `time` features, `tokio-util` for the last stage, and tokio's `test-util` for the paused clock in the tests. Until stretch 3 uses it, cargo warns "unused dependency `tokio-util`". Leave it in.

**The rank.** `src/lib.rs` has the taxis and the rank, and you won't need to change either:

```rust
pub struct Taxi { pub call_sign: String }      // such as "Calder 7"
impl Taxi {
    pub fn new(call_sign: &str) -> Taxi
}

#[derive(Clone)]
pub struct Rank                                // a handle: clones share one queue of taxis
impl Rank {
    pub fn new() -> Rank                       // no taxis
    pub fn arrive(&self, taxi: Taxi)           // a taxi joins the back of the rank
    pub async fn next_taxi(&self) -> Taxi      // waits for the taxi at the front, and takes it
    pub fn waiting(&self) -> Vec<Taxi>         // the taxis on the rank now, front first
}
```

`next_taxi` waits as long as it takes: with no taxi coming, it never finishes.

**The tests.** As in Launderette, every test runs under `#[tokio::test(start_paused = true)]`, so "thirty seconds" takes no time at all, and the tests check times exactly with `tokio::time::Instant`. Taxis arrive from little tasks the tests spawn, which sleep and then call `arrive`. Every test also waits for your code with an hour's limit: if your code would wait for ever, the paused clock jumps straight to the hour and the test fails at once with "still waiting after an hour for ...", saying what it was waiting for, rather than hanging.

<!-- stage: core -->
A customer waits for a taxi, but only so long:

```rust
pub async fn wait_for_taxi(rank: &Rank, patience: Duration) -> Option<Taxi>
```

`Duration` is `std::time::Duration`. It returns the taxi if one comes within `patience`. If none has come when `patience` runs out, the customer gives up at that moment and it returns `None` without taking a taxi, so one that arrives later is still on the rank for the next customer.

The starter's version is fine when a taxi comes in time: two of the six core tests pass. The rest fail like this:

```text
still waiting after an hour for wait_for_taxi to give up, with no taxi coming and 30 seconds' patience
```

```text
assertion `left == right` failed: should give up at 30 seconds, not wait for the taxi at 45
  left: 45s
 right: 30s
```

or with "a customer who gave up shouldn't take the taxi that came after", when the late taxi has gone from the rank.

**A time limit on a future.** `tokio::time::timeout(duration, future)` wraps any future in a limit. Awaiting it gives `Ok(output)` if the future finished in time, and `Err(Elapsed)` if the time ran out first. Here it is on a kettle:

```rust
use tokio::time::{timeout, Duration};

match timeout(Duration::from_secs(90), kettle.boil()).await {
    Ok(water) => make_tea(water),
    Err(_) => println!("gave up on the kettle"),
}
```

`Elapsed` is `tokio::time::error::Elapsed`; it says only that time ran out. Fix `wait_for_taxi`.

<!-- stage: stretch1 -->
Customers can cancel a booking while they wait. The code is in `src/stretch1.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`:

```rust
pub mod stretch1;
```

Until you do, the stage's tests stop with **E0432** "unresolved import `l9_taxi_rank::stretch1`", labelled "could not find `stretch1` in `l9_taxi_rank`". The module compiles as it is, and has:

```rust
pub enum Outcome {
    Picked(Taxi),   // a taxi came first
    Cancelled,      // the customer cancelled, or hung up, first
    GaveUp,         // the customer's patience ran out first
}

pub async fn book(rank: &Rank, patience: Duration, cancel: oneshot::Receiver<()>) -> Outcome
```

`book` waits for whichever comes first: a taxi, a cancel, or the end of `patience`. It ends the moment one of them happens, and a taxi that arrives after a cancel or after the customer gave up stays on the rank.

**A oneshot channel.** `tokio::sync::oneshot::channel()` makes a pair for sending exactly one value from one place to another: a `Sender`, whose `send(value)` delivers it, and a `Receiver`. The `Receiver` is itself a future: awaiting it gives `Ok(value)` once the value is sent, or `Err(RecvError)` if the `Sender` is dropped without sending. The customer holds the `Sender`, so both mean the same thing here: sending `()` is cancelling, and dropping the `Sender` is hanging up, which counts as cancelling too. `try_recv` looks without waiting.

With the starter, a customer who cancels after ten seconds isn't told until the taxi comes, or until their patience runs out half an hour later:

```text
assertion `left == right` failed: the booking should end when the customer cancels, not when the taxi comes
  left: 60s
 right: 10s
```

**Waiting for whichever comes first.** `tokio::select!` waits on several futures at once and runs the branch of the first one to finish. Each branch is a pattern, `=`, a future, `=>` and what to do with its output:

```rust
use tokio::time::{sleep, Duration};

let breakfast = tokio::select! {
    toast = toaster.pop() => Breakfast::Toast(toast),
    () = sleep(Duration::from_secs(300)) => Breakfast::Nothing,
};
```

The whole `select!` is an expression, so every branch gives a value of the same type. A pattern of `_` takes any output.

<!-- stage: stretch2 -->
Now the dispatcher, which takes bookings by phone and sends taxis to them. Add `pub mod stretch2;` to `src/lib.rs`; until you do, the tests stop with E0432 as before. `src/stretch2.rs` has:

```rust
pub struct Booking { pub name: String, pub pickup: String }
pub struct Job { pub taxi: Taxi, pub booking: Booking }
pub struct Shift {
    pub jobs: Vec<Job>,           // every taxi sent out, in order
    pub waiting: Vec<Booking>,    // bookings with no taxi yet when the line closed, oldest first
}

pub async fn dispatch(line: mpsc::Receiver<String>, rank: &Rank) -> Shift
```

**An mpsc channel.** The phone line is a `tokio::sync::mpsc` channel, which carries any number of messages from one or more `Sender`s to one `Receiver`. Awaiting `recv()` on the `Receiver` gives `Some(message)` when the next one comes, and `None` once every `Sender` has been dropped, which here means the line has closed. Chip shop, later in this level, is all about channels; this is all you need here.

A call is two messages: the customer's name, then where to pick them up. Each call becomes a booking at the back of the queue. Whenever a booking is waiting and a taxi is on the rank, the taxi goes to the oldest booking straight away, even in the middle of someone else's call. A taxi that comes in with no booking waiting stays on the rank. When the line closes, `dispatch` returns the shift.

The starter's loop uses `select!` with a precondition, `, if !waiting.is_empty()`, after the taxi branch: when the condition is false, that branch is left out of this round, so no taxi is taken with nobody to send it to. Most days it works. The tests' `phone_line` helper plays a caller who sends each message at a set second and hangs up at another, and when a taxi comes in between a caller's name and pickup, the booking is lost every time, or worse, garbled:

```text
assertion `left == right` failed: Bea's booking was lost or garbled when the taxi came in during her call
  left: []
 right: [Booking { name: "Bea", pickup: "Station Road" }]
```

Find out where Bea's name goes, and restructure `dispatch` so nothing is lost. Keep the shape: one loop that waits for the phone and the rank at once. A test checks that a taxi still goes out the moment it arrives, while a call is half done.

A future is *cancel safe* if dropping it before it finishes loses nothing. That's worth knowing about every future you put in a `select!` that runs in a loop.

<!-- stage: stretch3 -->
Last, the booking office, which runs each booking on a task of its own and has to stop them all at closing time. Add `pub mod stretch3;` to `src/lib.rs`; until you do, the tests stop with E0432 as before. `src/stretch3.rs` uses `Outcome` from stretch 1, and has:

```rust
pub struct Ticket { pub name: String, pub outcome: Outcome }

pub struct Office                    // fields private: the rank, the shutdown token, the booking tasks
impl Office {
    pub fn new(rank: Rank, shutdown: CancellationToken) -> Office
    pub fn book(&mut self, name: &str, patience: Duration) -> CancellationToken
    pub async fn finish(self) -> Vec<Ticket>    // waits for every booking to end; in booking order
}
```

- `book` spawns a task that waits for a taxi for up to `patience`, and returns the customer's token.
- Cancelling the customer's token cancels that booking and no other, and doesn't shut the office.
- Cancelling `shutdown` cancels every booking still waiting, and every customer's token too, whether their booking is still waiting or has already ended, so every customer knows.
- A booking ends at once when it's cancelled, either way, and leaves the rank alone. Otherwise it ends with `Picked` or `GaveUp`, as in stretch 1.

**A cancellation token.** `tokio_util::sync::CancellationToken` is a flag that tasks can wait on. Clones share one flag. `cancel()` sets it, `is_cancelled()` reads it, and `cancelled()` is a future that finishes once it's set, at once if it already is. `child_token()` makes a new token that is cancelled when its parent is, but whose own `cancel()` doesn't reach the parent. Here's one stopping a lighthouse's lamp, which would otherwise turn for ever:

```rust
use tokio_util::sync::CancellationToken;

let stop = CancellationToken::new();
let lamp = tokio::spawn({
    let stop = stop.clone();
    async move {
        tokio::select! {
            () = stop.cancelled() => println!("lamp off"),
            () = turn_for_ever() => {}
        }
    }
});
stop.cancel();
lamp.await.unwrap();
```

The starter's office gets both halves wrong. A shutdown at sixty seconds isn't noticed until each customer's half hour of patience is up:

```text
assertion `left == right` failed: every booking should stop the moment the office shuts down
  left: 1800s
 right: 60s
```

And when one customer cancels, every booking is cancelled and the office shuts with it.
