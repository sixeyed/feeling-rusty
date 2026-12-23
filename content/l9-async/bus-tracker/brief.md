Fellside Buses runs two depots, North and South, and a control room with a board that shows where every bus was last seen. Each bus reports its position as it passes a stop, and each depot sends its buses' reports down a channel. The board's code, a small crate, was written for yesterday's reports, collected in a list. Over four stages you'll make it read them live: as a stream, then as alerts for late buses from both depots at once, then with each bus's route looked up a few at a time, and last through a trait, so the board can read reports from any source.

**The crate.** `src/bus.rs` has the report, and `src/board.rs` the board, both brought out in `src/lib.rs` with `pub use`. You won't need to change them:

```rust
pub struct Position {
    pub bus: u32,             // fleet number
    pub stop: String,         // the stop it has just passed
    pub at: u32,              // minutes past midnight
    pub minutes_late: u32,    // behind the timetable; 0 is on time
}
impl Position {
    pub fn new(bus: u32, stop: &str, at: u32, minutes_late: u32) -> Position
}
pub fn clock(hour: u32, minute: u32) -> u32     // clock(17, 30) is 1050

pub struct Board                               // the latest Position of each bus
impl Board {
    pub fn new() -> Board
    pub fn record(&mut self, position: Position)   // replaces that bus's earlier report
    pub fn where_is(&self, bus: u32) -> Option<&Position>
    pub fn buses(&self) -> Vec<u32>                // fleet numbers, lowest first
    pub fn reports(&self) -> usize                 // every report recorded
}
pub fn replay(positions: impl IntoIterator<Item = Position>) -> Board
```

Each stage's functions are yours to write, in a module of your own (`src/tracking.rs`, say) brought out in `src/lib.rs` with `pub use`, as the crate does already. The tests import everything from the crate's root.

`Cargo.toml` has every crate the challenge needs: `tokio` with `macros`, `rt`, `sync` and `time`; `tokio-stream`, tokio's companion crate for streams; and `futures`, with its default features off and `std` on, for stretch 2. Until stretch 2 uses it, cargo warns "unused dependency `futures`", and until the core uses it, the same for `tokio-stream`. Leave them in.

**The tests.** As in the rest of this level, every test runs under `#[tokio::test(start_paused = true)]` and checks times exactly with `tokio::time::Instant`. A depot in the tests is a little task that sends each report down an `mpsc` channel at a set second, and then either closes the channel or keeps it open for ever, as a real depot does. Every test waits for your code with an hour's limit on the paused clock, so code that would wait for ever fails at once with "still waiting after an hour for ...", saying what it was waiting for.

<!-- stage: core -->
`replay` reads a list with a `for` loop. Reports that arrive over time need the async version of an iterator.

**A stream** is to an iterator what an `async fn` is to a function: it gives back items one at a time, and may have to wait for each. The trait is `Stream`, with an `Item` type, as an iterator has. It lives in a small crate that `tokio-stream` and `futures` both re-export, so `tokio_stream::Stream` and `futures::Stream` are the same trait. You don't call its one method yourself. Instead you bring in an extension trait, `tokio_stream::StreamExt`, whose methods work on every stream, and `next()` gives a future of `Option<Item>`: `Some` for the next item when it comes, `None` once the stream has ended. So a stream is read with `while let`, and an `.await`:

```rust
use tokio_stream::{Stream, StreamExt};

async fn warmest<S>(mut readings: S) -> Option<f64>
where
    S: Stream<Item = f64> + Unpin,
{
    let mut warmest = None;
    while let Some(reading) = readings.next().await {
        warmest = Some(reading.max(warmest.unwrap_or(reading)));
    }
    warmest
}
```

Without `use tokio_stream::StreamExt`, `next` is **E0599** "no method named `next` found for type parameter `S` in the current scope". The `Unpin` in the bound is there because of how the future `next` gives back works. Each time it's polled, it asks the stream for its next item, and asking needs the stream *pinned*: promised to stay put in memory. That future holds only a `&mut` to the stream, and it can only make that promise for a stream that's `Unpin`, which means one that doesn't mind being moved. Leave the bound out and it's **E0277** "`S` cannot be unpinned". The channel streams and adapters in this challenge are all `Unpin`, and Egg timer, next in this level, explains pinning.

`tokio_stream::iter(vec)` makes a stream from anything you can iterate over, and `tokio_stream::empty()` makes one that has already ended; the tests use both. A `tokio::sync::mpsc::Receiver` isn't a stream, but `tokio_stream::wrappers::ReceiverStream::new(receiver)` wraps one into a stream that ends when every sender has gone.

Write three functions:

```rust
pub fn positions(feed: mpsc::Receiver<Position>) -> impl Stream<Item = Position> + Unpin

pub async fn track<S>(positions: S) -> Board
where
    S: Stream<Item = Position> + Unpin,

pub async fn first_sighting<S>(positions: S, bus: u32) -> Option<Position>
where
    S: Stream<Item = Position> + Unpin,
```

- `positions` turns a depot's channel into a stream of its reports, which ends when the depot closes the channel.
- `track` records every report on a new board as it arrives, and gives back the board once the stream has ended. It's `replay` for a stream.
- `first_sighting` reads reports until bus `bus` reports, and gives back that report at once, without reading another. If the stream ends first, it gives `None`.

```rust
let board = track(positions(north)).await;   // once the North depot closes its channel
```

A depot's channel can stay open all day, so `first_sighting` mustn't wait for the end of the stream before it looks. One test passes it `&mut feed`, and then reads the next report from `feed` itself: like `&mut` an iterator, `&mut` a stream that's `Unpin` is a stream too, so a function that takes a stream by value can read part of one and leave the rest.

On the starter, the core tests stop with **E0432** "unresolved imports `l9_bus_tracker::first_sighting`, `l9_bus_tracker::positions`, `l9_bus_tracker::track`".

<!-- stage: stretch1 -->
The controller doesn't watch the board, only the buses that are running late, from both depots, until the end of the evening shift.

**Adapters.** `StreamExt` has adapters like an iterator's: each takes a stream and gives back a new one, and, as with iterators, nothing is read until the new stream is. Four of them:

- `filter(|item| ...)` keeps the items for which the closure gives `true`.
- `map(|item| ...)` turns each item into something else.
- `take_while(|item| ...)` passes items on until the first one for which the closure gives `false`, and then ends, without passing that one on. It ends the stream even if the stream it reads from never would.
- `a.merge(b)` reads two streams of the same item type at once and passes each item on as it arrives, from whichever stream it comes. It ends when both have ended.

The closures are plain ones, as an iterator's are; `filter` and `take_while` get a reference to the item. On something that isn't buses:

```rust
let warm_hours = kitchen_readings
    .merge(hall_readings)
    .filter(|reading| reading.celsius >= 20.0)
    .map(|reading| reading.hour);
```

Add an alert type and a function:

```rust
pub struct Late {
    pub bus: u32,
    pub stop: String,     // the stop in the report
    pub minutes: u32,     // the report's minutes_late
}

pub fn late_buses<N, S>(north: N, south: S, threshold: u32, until: u32) -> impl Stream<Item = Late> + Unpin
where
    N: Stream<Item = Position> + Unpin,
    S: Stream<Item = Position> + Unpin,
```

Derive `Debug`, `Clone`, `PartialEq` and `Eq` on `Late`, as `Position` does, so the tests can compare alerts.

- Reports from both depots come through as they arrive, in the order they arrive.
- A report becomes an alert if the bus is `threshold` minutes late or more.
- The alerts end at the first report, from either depot, whose `at` is `until` or later, late or not, and that report isn't an alert. Both depots' channels may still be open: the alerts end anyway. If no such report comes, the alerts end when both depots' streams have ended.
- `late_buses` reads nothing from either depot until its own stream is read.

The tests can't see which adapters you used, only what comes out and when. One test sends a report down each depot's channel before it calls `late_buses`, and checks with each sender's `capacity()` that neither report has been taken before the alerts are read, so a task that reads the depots in the background fails it. A stream written by hand that reads lazily would pass too; the stage asks for the adapters, and that part is taught, not checked.

<!-- stage: stretch2 -->
For the controller's map, each report needs the route the bus is running. Routes come from the depot's scheduling system, one bus at a time, and a lookup takes a few seconds. One after another is too slow; all at once swamps the system.

**A stream of futures.** Map each item to a future, and the `futures` crate's `StreamExt` can run several of them at once:

- `buffered(n)` runs up to `n` of the futures at once and gives back their outputs in the order the futures came.
- `buffer_unordered(n)` runs up to `n` at once and gives back each output as soon as its future finishes. When one finishes, the next waiting future starts.

Both are lazy: nothing starts until the stream they give back is read, and they start no more futures than `n`. On one task, with no spawning. Here's a kitchen that cooks four orders at a time:

```rust
use futures::StreamExt;

let meals = orders
    .map(|order| async move { cook(order).await })
    .buffer_unordered(4);
```

`tokio-stream` has no `buffer_unordered`, and both crates call their extension trait `StreamExt`, with many of the same method names. Import both into one module and it's **E0252** "the name `StreamExt` is defined multiple times". Import one of them `as _` to get round that, and every method the two share, `map` included, is **E0034** "multiple applicable items in scope". The way out is a module for this stage that imports only `futures::StreamExt`, as each stage so far has had a module of its own. `futures::Stream` is the same trait as `tokio_stream::Stream`, so streams pass freely between the two.

Add a type and a function:

```rust
pub struct Sighting {
    pub position: Position,
    pub route: String,      // such as "72"
}

pub fn with_routes<S, F, Fut>(positions: S, lookup: F, limit: usize) -> impl Stream<Item = Sighting> + Unpin
where
    S: Stream<Item = Position> + Unpin,
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = String>,
```

`Future` is `std::future::Future`. Derive `Debug`, `Clone`, `PartialEq` and `Eq` on `Sighting`.

- `lookup(bus)` gives a future that looks up the route of bus `bus`. Call it once for every report.
- No more than `limit` lookups run at once, and when one finishes, the next starts. `limit` is at least 1.
- Each sighting comes back as soon as its lookup finishes, whatever order the reports came in.
- Nothing is looked up until the sightings are read.

The tests' lookups come from a helper that counts how many have started and how many are running at once, and sleeps on the paused clock for the time each bus's lookup takes. Its futures aren't `Send`, so they can't be put on tasks of their own: this stage is one task running several futures, as `join!` did in Launderette, but with the number decided at run time and a limit on it.

If the compiler stops with **E0507** "cannot move out of `lookup`, a captured variable in an `FnMut` closure", the closure you pass to `map` is trying to move `lookup` into a future it gives away, and a closure that's called again and again can only do that once.

<!-- stage: stretch3 -->
The board reads depots' channels, but reports also come from buses' radios, from a replay of yesterday for training, and soon from a supplier's live feed. One trait over all of them lets the board read any.

**`async fn` in a trait.** A trait's method can be an `async fn`, and so can each type's version of it. Generic code calls it and awaits it like any other:

```rust
pub trait Kettle {
    async fn boil(&mut self) -> Water;
}

impl Kettle for Electric {
    async fn boil(&mut self) -> Water { /* awaits as it likes */ }
}

async fn make_tea<K: Kettle>(kettle: &mut K) -> Tea {
    brew(kettle.boil().await)
}
```

An `async fn` is shorthand for a function that returns `impl Future`, and in a trait it can be written out that way, with more bounds on the future if you need them. An `impl` can still use `async fn` for a method that the trait wrote out:

```rust
pub trait Kettle {
    fn boil(&mut self) -> impl Future<Output = Water>;
}
```

`Future` is `std::future::Future`. Each type that implements the trait has its own future type for the method, and the trait says only what its declaration says about it.

Write a trait, an `impl` of it, and two functions:

```rust
pub trait Feed {
    async fn next_position(&mut self) -> Option<Position>;   // as a start
}

impl Feed for mpsc::Receiver<Position>

pub async fn track_feed<F: Feed>(feed: F) -> Board
pub fn spawn_tracker<F>(feed: F) -> JoinHandle<Board>        // tokio::task::JoinHandle
where
    F: Feed + Send + 'static,
```

- `next_position` waits for the feed's next report, and gives `None` once it has no more. For a depot's channel, that's when the channel closes.
- `track_feed` is `track` for a feed: it records every report on a new board and gives back the board when the feed ends.
- `spawn_tracker` runs `track_feed` on a task of its own, which starts at once.

With the trait as written above, `track_feed` works, but `spawn_tracker` doesn't compile: "future cannot be sent between threads safely", at the call to `track_feed`, with the note "future is not `Send` as it awaits another future which is not `Send`". Leave `spawn_tracker` out for a moment and the crate builds, with a warning: "use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified". Car wash showed what makes a future `Send`; here the question is what the trait promises about every feed's future, not just the ones you know about. Change the trait so that a tracker over any feed can go on a task.

The tests implement `Feed` for a bus's radio of their own, with `async fn next_position`, and track both radios and channels on tasks. They also have a helper, `on_a_task`, that spawns `track_feed` for any `F: Feed + Send + 'static`. It only builds once the trait promises a `Send` future: until then it's **E0277** "`impl Future<Output = Option<Position>>` cannot be sent between threads safely", with the note "`<F as Feed>::next_position` is an `async fn` in trait, which does not automatically imply that its future is `Send`".

`Box<dyn Feed>` is the other way to take any feed, and it doesn't compile, with either form of the trait: **E0038** "the trait `Feed` is not dyn compatible" (with the module's path in front of `Feed` if the trait is in one). Nothing here needs it; the walkthrough explains why, and what people do instead. That part is taught, not checked.
