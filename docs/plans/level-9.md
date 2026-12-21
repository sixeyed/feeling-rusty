# Plan: Level 9, "Async"

Status: approved 2026-12-21, with every proposal under "Open questions" accepted as written.

## Goal

Level 9, "Advanced Rust", has one challenge (Polite fetcher) and 40 planned topics, 21 of them async. Finished levels have six to eight challenges and about twenty topics. So the level splits in two:

- **Level 9, "Async"**: async and await on tokio, from the first `.await` to an HTTP service that shuts down cleanly. This plan.
- **Level 10, "Advanced Rust"**: unsafe, macros and the sharper corners of the type system. Its own plan, next.

This plan adds seven challenges to Level 9 and keeps Polite fetcher as the third of eight. It keeps the shape of Levels 2 to 8: one core plus three stretches, 30 to 50 minutes, and every stage works with cargo, rustc, clippy and rustfmt alone.

## The levels after the split

| Level | Title | Directory | State |
|---|---|---|---|
| 9 | Async | `l9-async` | this plan; was `l9-advanced` |
| 10 | Advanced Rust | `l10-advanced` | next plan; empty and greyed out until then |
| 11 | Maintainer track | `l11-maintainer` | was Level 10; one challenge, now `l11-issue-quoted-fields` |

The Maintainer track has 28 topics and may split later in the same way, which would end at twelve levels. Only unfinished, greyed-out levels are renumbered, so no learner's progress on a finished level moves.

## Which topics go where

**Stay in Level 9 (21):** `async-await`, `tokio`, `join-set`, `semaphore`, `timeout`, `retry-backoff`, `select`, `cancellation`, `generic-futures`, `futures-and-polling`, `async-runtimes`, `streams`, `reqwest-and-http`, `http-service`, `graceful-shutdown`, `pin-and-unpin`, `send-futures`, `locks-across-await`, `spawn-blocking`, `async-fn-in-traits`, `tokio-channels`.

**Move to Level 10 (19):** `const-generics`, `const-fn`, `higher-ranked-trait-bounds`, `unsafe-basics`, `raw-pointers`, `static-mut`, `maybeuninit`, `undefined-behaviour`, `unsafe-invariants-and-safety-docs`, `miri`, `ffi-strings`, `declarative-macros`, `reading-macros`, `procedural-macros`, `attributes`, `cfg`, `panic-hooks-and-backtraces`, `fuzzing`, `profiling`.

## The challenges

| Order | Id | Kind | Topics | Idea |
|---|---|---|---|---|
| 10 | `l9-launderette` | write | async/await, tokio, JoinSet | A launderette with several machines. Run one wash, then several at once, first on one task and then on many. |
| 20 | `l9-taxi-rank` | fix-bug | timeouts, `select!`, cancellation | A dispatcher that waits for whichever comes first: a taxi, a cancelled booking or the customer giving up. It loses a booking now and then. |
| 30 | `l9-polite-fetcher` | write | semaphores, retry and backoff, generic futures | As built: fetch many URLs at once, then politely. It now follows two challenges that teach what it assumes. |
| 40 | `l9-chip-shop` | write | tokio channels | Orders go from the counter to the fryer and back. A queue that pushes back when it's full, a reply for each order, and a board everyone watches. |
| 50 | `l9-car-wash` | fix-compile | Send futures, locks across await, `spawn_blocking` | A booking service the compiler refuses to spawn, and once it builds, one slow job stops every other. |
| 60 | `l9-bus-tracker` | extend | streams, async fn in traits | Bus positions arrive as a stream. Filter and combine them, look several up at once, then take positions from any source through a trait. |
| 70 | `l9-egg-timer` | write | futures and polling, Pin and Unpin, async runtimes | What `.await` is made of: write a future by hand, wake it from another thread, wrap one future in another, and run them on an executor of your own. |
| 80 | `l9-status-page` | extend | reqwest and HTTP, an HTTP service, graceful shutdown | The capstone: the status page Polite fetcher was written for. Check real endpoints, serve the results, and stop without dropping a request. |

Prerequisites chain in order: each challenge lists the one before it, and Launderette lists `l8-shipping-rates`. Polite fetcher's prerequisite changes from `l6-log-crunch` to `l9-taxi-rank`.

### Stages

**Launderette** (write)
- core: `async fn` and `.await`: a wash is an async function that sleeps on tokio's clock. `#[tokio::main]` and `#[tokio::test]`. Nothing runs until it's awaited, and two washes awaited one after the other take the sum of their times.
- stretch1: at once on one task: `tokio::join!` runs washes together and takes the longest time, and `tokio::try_join!` stops at the first failure.
- stretch2: tasks: `tokio::spawn` and `JoinHandle`. Why a task needs `'static` and `Send`, and what `JoinError` says when a task panics.
- stretch3: `JoinSet`: a number of washes known only at run time, results taken as they finish, and `abort_all` when the shop closes.

**Taxi rank** (fix-bug)
- core: `tokio::time::timeout`: a booking waits for a taxi, but only so long. The starter waits for ever; the tests run on a paused clock, so "thirty seconds" takes no time.
- stretch1: `select!`: wait for a taxi or for the customer to cancel, whichever comes first. The branch that loses is dropped, and that is what cancelling a future means.
- stretch2: cancellation safety: the dispatcher's loop uses `select!` over a function that reads two messages, and when the other branch wins between them the first message is lost. Find it and restructure so nothing is half done when a future is dropped.
- stretch3: telling tasks to stop: a `CancellationToken` passed to every booking task, `cancelled()` as a `select!` branch, and a child token for one booking.

**Polite fetcher** (write, as built)
- core: fetch a batch at once, results in input order.
- stretch1: a concurrency limit with a `Semaphore`.
- stretch2: a timeout for each attempt, and retries with exponential backoff.
- stretch3: stop when a shutdown future completes.

**Chip shop** (write)
- core: `mpsc`: the counter sends orders and the fryer receives them. The channel is bounded, so when the queue is full `send` waits; `try_send` reports a full queue instead.
- stretch1: a reply for each order: each message carries a `oneshot::Sender`, so the counter can await its own order. One task owns the fryer's state and nothing is locked.
- stretch2: one value, many readers: a `watch` channel for the "now serving" number, and `broadcast` for announcements. What a slow `broadcast` receiver sees when it falls behind.
- stretch3: closing time: when every sender is dropped `recv` returns `None`. Finish the orders in the queue, then stop, and see why a forgotten clone of the sender keeps the shop open.

**Car wash** (fix-compile)
- core: a future that isn't `Send`: `tokio::spawn` refuses the booking task because an `Rc` is alive across an `.await`. Read the error, which names the value and the await, and fix it.
- stretch1: a lock across an await: a `std::sync::MutexGuard` held over `.await` is the same error. Shorten the guard's scope, and learn when `tokio::sync::Mutex` is the right lock. Clippy's `await_holding_lock` is on, and a `clippy` check holds the stage to it.
- stretch2: blocking the runtime: the wash itself is a slow, synchronous call, and on a single-threaded runtime it stops every other task. Move it to `spawn_blocking`.
- stretch3: the shortest critical section: the starter holds an async lock while it waits for the wash, so bookings queue behind one car. Copy out what's needed, release the lock, and take it again to record the result.

**Bus tracker** (extend)
- core: a stream is an iterator you await: read positions with `StreamExt::next` in a `while let` loop, from a channel wrapped as a stream.
- stretch1: adapters: `filter`, `map`, `take_while` and `merge`, to turn two depots' feeds into one stream of late buses.
- stretch2: several at once: `buffer_unordered` looks up each bus's route with at most `n` lookups in flight, and results come back in whatever order they finish.
- stretch3: `async fn` in a trait: a `Feed` trait so the tracker can read from any source. It works with generics; see why `dyn Feed` doesn't, and why a spawned task needs the method to promise a `Send` future.

**Egg timer** (write)
- core: a future by hand: implement `Future` for a countdown that returns `Pending` a set number of times. `poll`, `Context` and `Poll`, and why it must wake itself before it returns `Pending`.
- stretch1: a real waker: a timer completed by another thread. Store the `Waker`, call it when the time is up, and replace it if the future is polled again from a different task.
- stretch2: `Pin`: write `Timed<F>`, a future that wraps another and reports how many polls it took. `Pin<&mut Self>`, `Box::pin`, the `pin!` macro and what `Unpin` promises.
- stretch3: an executor: `block_on` in thirty lines, with a waker that unparks the thread. It runs the futures from the earlier stages with no tokio at all. What a runtime adds on top, and the difference between tokio's current-thread and multi-thread flavours.

**Status page** (extend, the capstone)
- core: a client: check an endpoint with `reqwest`: the status code, `error_for_status`, a JSON body into a struct, and a timeout. The tests start a server on a local port.
- stretch1: checking many: a background task checks every endpoint on an interval, with a limit on how many run at once, and keeps the latest results where the service can read them.
- stretch2: a service: `axum` routes for `/status` and `/status/{name}`, shared state, JSON out, and a 404 for a name it doesn't know.
- stretch3: stopping cleanly: `with_graceful_shutdown` lets requests in flight finish, the checker task stops on a `CancellationToken`, and `main` waits for both before it exits.

## No engine change expected

Every stage is a `test` check, with `clippy` checks in Car wash. Three things the engine hasn't met before will be tried in the first task, before any challenge is written:

- a test that binds `127.0.0.1:0`, on macOS, on Linux in CI and in the container;
- a test that hangs: the runner's timeout must report it as a failed stage, with the output so far;
- a `fix-compile` starter whose only error is a future that isn't `Send`.

If any of them needs the engine, the change goes in this plan's "As built".

## Tests in this level

Level 7's rules for crates still apply. Added here:

- **Time is paused.** Any test with a sleep or a timeout in it runs under `#[tokio::test(start_paused = true)]`, so durations are exact and nothing waits in real time. No test asserts that something was fast.
- **A hang fails, it doesn't stall.** Under a paused clock a deadlocked test's timeout fires at once. A test on real threads (Car wash's blocking stage, Egg timer's waker) is bounded by a generous real timeout, five seconds, which only a hang can reach.
- **The runtime's flavour is stated.** A test that depends on one thread or on several says so in its attribute, and the brief says why.
- **Servers are local.** A test that needs HTTP starts its own listener on `127.0.0.1:0` and reads the port back. Nothing leaves the machine, and no port number is fixed.
- **"Not Send" is a compile error.** It can't be a test that fails, so Car wash is `fix-compile`: the starter doesn't build, and the tests spawn the fixed code.

## Crates

| Crate | Used by | Notes |
|---|---|---|
| `tokio` | every challenge but Egg timer's last stage | only the features each challenge needs; `test-util` as a dev-dependency |
| `tokio-util` | Taxi rank, Status page | for `CancellationToken` |
| `tokio-stream`, `futures` | Bus tracker | stream wrappers and `buffer_unordered` |
| `reqwest` | Status page | `default-features = false` with `json`: no TLS, since every request is to a local port, so nothing links OpenSSL |
| `axum`, `serde`, `serde_json` | Status page | |

Status page has the slowest first build in the app so far, a minute or two for `hyper` and its dependencies. The brief says so.

## Other work

- Titles and reading links for the 21 topics in `content/coverage/topics.toml`.
- `Dockerfile`: confirm the image's pre-fetch picks up the new crates and that Status page builds offline in it.
- `docs/authoring.md`: the rules above.
- `README.md`, `docs/design.md` and the home page: the status line, and `ready = true` for Level 9.

## Not in this plan

- Level 10's challenges, and any split of the Maintainer track.
- Other runtimes. `async-std` and `smol` are named in Egg timer's walkthrough, never used.
- TLS, HTTP/2, websockets and gRPC.
- `unsafe`. Egg timer's wrapper is written for `Unpin` futures and `Box::pin`; `pin-project` is shown in the walkthrough, and pin projection by hand waits for Level 10.
- A release.

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all eight Level 9 challenges and no uncovered Level 9 topic.
- Level 9 opens in the app without `--all-levels`.
- The container image builds, and Status page's solution passes its tests in it with no network.

## Open questions

- **Polite fetcher as built, or rewritten.** It teaches nine topics in one challenge, which was right when it was the level's only one. Proposed: keep its code and tests, move it to third, trim its brief where the first two challenges now cover the ground, and review it for repetition once the others are written, as Inventory CLI was.
- **`CancellationToken` needs `tokio-util`.** A `watch` channel or a `oneshot` does the same job with tokio alone. Proposed: `tokio-util`, since the token is what tokio's own shutdown guide uses and what the learner will meet in other people's code.
- **`axum` for the service.** Proposed: yes. It's the tokio project's framework and the most used; `hyper` alone is a different, lower-level lesson.
- **Streams and async traits in one challenge.** They share a challenge only because each is too small for four stages. The alternative is async traits in Status page, behind a `Transport` trait for the client, which makes the capstone heavier.
- **Egg timer near the end.** How futures work comes seventh, after the learner has used them for six challenges. Putting it first is the other defensible order; proposed late, because `Pin` and wakers answer questions the learner only has after using async for a while.
- **Eight challenges.** One more than Level 8. Chip shop has a single topic but four kinds of channel; it could lose a stage to make room, but nothing else in the level fits there.
