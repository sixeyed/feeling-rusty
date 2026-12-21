<!-- stage: core -->
A stream is an iterator whose `next` might have to wait, so the code reads almost exactly like the iterator version, with an `.await` at the point where it waits:

```rust
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::{Stream, StreamExt};

use crate::{Board, Position};

pub fn positions(feed: mpsc::Receiver<Position>) -> impl Stream<Item = Position> + Unpin {
    ReceiverStream::new(feed)
}

pub async fn track<S>(mut positions: S) -> Board
where
    S: Stream<Item = Position> + Unpin,
{
    let mut board = Board::new();
    while let Some(position) = positions.next().await {
        board.record(position);
    }
    board
}

pub async fn first_sighting<S>(mut positions: S, bus: u32) -> Option<Position>
where
    S: Stream<Item = Position> + Unpin,
{
    while let Some(position) = positions.next().await {
        if position.bus == bus {
            return Some(position);
        }
    }
    None
}
```

The `Stream` trait itself has one required method, `poll_next`, which is to `next` what `Future::poll` is to `.await`: the low-level call the runtime makes, which Egg timer opens up. You'll rarely write it. `StreamExt` is an extension trait, implemented for every stream, that adds the methods you do use, and `next` is one of them. `tokio-stream`'s documentation lists it as cancel safe: dropped before it finishes, it takes nothing from the stream, so it can be a branch of a `select!` in a loop, as `recv` was in Taxi rank.

`while let` is the stream's `for` loop. Rust has no `for await` yet. The standard library has an `AsyncIterator` trait, but only on nightly, which is why the ecosystem's `Stream` lives in the `futures-core` crate, which both `tokio-stream` and `futures` re-export.

In `first_sighting`, the `return` inside the loop is what matters. A version that gathers the whole stream with `collect` and then searches it gives the same answer for a stream that ends, and never answers for a depot that stays open all day. Like iterators, streams are read on demand, so stopping early leaves the rest unread, and the test that passes `&mut feed` reads the next report itself. `impl Stream for &mut S` needs `S: Unpin`, as `next` does.

`ReceiverStream` isn't the only way to make a channel a stream. `futures::stream::unfold` builds one from a state and an async closure, and `tokio-stream` has wrappers for the other channels: `BroadcastStream` and `WatchStream`, behind its `sync` feature.

<!-- stage: stretch1 -->
The alerts are one chain of adapters, and the brief's rules fix the order of the links:

```rust
use tokio_stream::{Stream, StreamExt};

pub fn late_buses<N, S>(north: N, south: S, threshold: u32, until: u32) -> impl Stream<Item = Late> + Unpin
where
    N: Stream<Item = Position> + Unpin,
    S: Stream<Item = Position> + Unpin,
{
    north
        .merge(south)
        .take_while(move |position| position.at < until)
        .filter(move |position| position.minutes_late >= threshold)
        .map(Late::from)
}
```

with `impl From<Position> for Late`, which moves the stop's `String` across rather than cloning it.

`merge` comes first, because the end of the shift from either depot ends everything. With a `take_while` on each depot before the merge, each depot's stream ends on its own, and the merged stream waits for both: South's buses would still alert after North's 18:01 report, and with South's channel open, the alerts never end. `take_while` comes before `filter`, because an on-time report after six o'clock ends the shift too. The other way round, `filter` drops it, and the stream goes on until the next late bus after six, which may never come. Mixing up the order compiles, and gives different answers; a test checks each one.

`chain` is the other way to join two streams, and it's the wrong one here: it reads all of the first stream before any of the second, so it would wait for North to close before it read anything from South.

None of this does anything when `late_buses` is called. Each adapter wraps the one before in a new struct, and the whole thing only pulls reports from the depots when the controller's code awaits the next alert. That's why the function isn't `async`: it builds a stream and returns it, and the reading happens later. A spawned task that read the depots and forwarded alerts down a channel would give the same alerts, but it would take reports off the depots' channels as they arrive, whether anyone is listening or not.

Two cautions. `tokio-stream`'s documentation warns that chaining `merge` calls to join many streams breaks its fairness, and points to `StreamMap` for that. And `futures`' `StreamExt` has adapters with the same names whose closures give back a future: its `filter` gets `&item` and returns a future of `bool`. An `async move` block can't keep that reference, and the compiler says "lifetime may not live long enough", so work the answer out in the closure and hand back `futures::future::ready(answer)`.

<!-- stage: stretch2 -->
Each report becomes a lookup future, and `buffer_unordered` runs them:

```rust
use std::future::Future;

// futures' StreamExt, not tokio-stream's: only this one has
// `buffer_unordered`, and with both in scope `map` would be ambiguous.
use futures::{Stream, StreamExt};

pub fn with_routes<S, F, Fut>(positions: S, mut lookup: F, limit: usize) -> impl Stream<Item = Sighting> + Unpin
where
    S: Stream<Item = Position> + Unpin,
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = String>,
{
    positions
        .map(move |position| {
            let route = lookup(position.bus);
            async move {
                Sighting {
                    route: route.await,
                    position,
                }
            }
        })
        .buffer_unordered(limit)
}
```

The closure is called once for each report, and gives a future that does nothing yet. `lookup` is called in the closure, not in the `async move` block: the block becomes a future that lives on after the closure returns, and moving `lookup` into the first one would leave none for the second, which is E0507. Calling `lookup` first only puts its future, `route`, in the block, along with the report.

`buffer_unordered(limit)` keeps up to `limit` of those futures in a `FuturesUnordered`, a set of futures that gives back each output as its future finishes. Each time it's polled, it pulls more reports from upstream until it holds `limit`, so one slow lookup holds one place while the others keep moving. `buffered(limit)` keeps the same number in flight but hands outputs back in the order the reports came, so a quick lookup behind a slow one waits; the order test catches that.

Everything here runs on the task that reads the stream. Nothing is spawned, which is why the futures needn't be `Send` or `'static`, and the tests' lookups are neither. Compare Polite fetcher, which put each request on a task with a `Semaphore`: tasks can run on several threads at once and outlive the caller, but need `Send + 'static` to do it. On one task, a lookup that blocked the thread would stall the rest, as Car wash's slow wash did, but awaiting lookups that wait on the network is just what it's for.

The laziness is the point as well as a detail. Read one sighting and drop the stream, and only the lookups already in its buffer ever started. `for_each_concurrent(limit, ..)` is the same idea with nothing to give back.

<!-- stage: stretch3 -->
The trait promises a `Send` future, and the rest is as simple as it looks:

```rust
use std::future::Future;

use tokio::sync::mpsc;
use tokio::task::JoinHandle;

pub trait Feed {
    fn next_position(&mut self) -> impl Future<Output = Option<Position>> + Send;
}

impl Feed for mpsc::Receiver<Position> {
    async fn next_position(&mut self) -> Option<Position> {
        self.recv().await
    }
}

pub async fn track_feed<F: Feed>(mut feed: F) -> Board {
    let mut board = Board::new();
    while let Some(position) = feed.next_position().await {
        board.record(position);
    }
    board
}

pub fn spawn_tracker<F>(feed: F) -> JoinHandle<Board>
where
    F: Feed + Send + 'static,
{
    tokio::spawn(track_feed(feed))
}
```

`async fn` in traits has been stable since Rust 1.75. Each type's `next_position` gives back its own future type, which only the compiler can name. When `track_feed` is generic over `F`, the only things it knows about `F`'s future are the ones the trait declares, and `async fn` declares only that it's a `Future`. So `track_feed(feed)` can't be shown to be `Send`, and `tokio::spawn` won't take it, even if every feed you've written is `Send`. Written out with `+ Send`, the trait makes the promise for every `impl`, and each `impl`, `async fn` or not, is checked against it. That's what the `async_fn_in_trait` lint warns about: with `async fn`, callers can't ask for `Send`, and adding the bound later breaks any `impl` whose future isn't `Send`.

The other way to ask, `F: Feed<next_position(..): Send>`, is return type notation, and is still unstable: E0658 "return type notation is experimental". The `trait-variant` crate generates a `Send` copy of a trait from the `async fn` one.

`dyn Feed` fails because a vtable has one entry per method with one return type, and each `impl` returns a future of a different type and size. The usual way out is to return a boxed future, `Pin<Box<dyn Future<Output = Option<Position>> + Send + '_>>`, which every `impl` can produce; the `async-trait` crate writes that for you, at the cost of an allocation for each call. Generics, as here, cost nothing, and are the place to start.
