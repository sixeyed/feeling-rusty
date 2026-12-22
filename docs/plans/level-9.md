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

## Checks as built

Every check beyond a stage's own `tests/<stage id>.rs`, as built. The design named Car wash's `clippy` check, and that is the only one: every other lesson in the level is pinned by its stage's tests or by the types the tests use, so no stage has a `source` check.

| Challenge | Stage | Check | Rule | Message |
|---|---|---|---|---|
| Car wash | stretch1 | clippy | `cargo clippy --all-targets -- -D warnings` is clean, with `#![deny(clippy::await_holding_lock)]` at the top of `src/lib.rs`, so a `std::sync::MutexGuard` held across an `.await` in a future that is never spawned fails it | the runner's own ("Clippy is clean") |

A stage not in the table runs its own test file and nothing else. Car wash's core is `fix-compile`, so its starter's build error is the check: "future cannot be sent between threads safely", which has no error code.

## As built

Where the level differs from the design above. The design expected no engine change, and there was one.

- **The engine change.** Task 1 tried the three things the engine hadn't met before, on throwaway challenges, through `rusty verify` and the HTTP API.
  - A test that binds `127.0.0.1:0` and makes a request to itself worked with no change, and a listener left by a failed run didn't break the next. Status page's and Bus tracker's tests do the same in the container (below).
  - A `fix-compile` starter whose only error is a future that isn't `Send` worked with no change. The runner shows rustc's text, which names the value and the `.await`.
  - A test that hangs was reported as a failed stage after 30 seconds, but not with the output so far. The runner killed `cargo` and not the test binary it had started, which lingered for up to a minute; it threw away what had been read from the run, so every test in the file showed as not run, even one that had passed; and its message spoke only of a loop that never ends, when the usual async hang is a wait for something that never comes.
  - So the change, in three commits: 9cd21ef, 5374c81 and "Leave an ignored SIGHUP alone, and bring the Level 9 record up to date with the engine". Each run of `cargo` is in a process group of its own, and its stdout and stderr are read as they arrive.
    - A hung stage. When the 30 seconds are up the whole group is killed: cargo, the test binary and anything they started. The engine then reaps what it is the parent of, which matters in the container, where it is PID 1 and nothing else would reap the test binary. Each test libtest had reported keeps its result, and the rest of the file is listed as not run. The learner sees the stage failed, with "The tests were stopped after 30 seconds. Something never finished: a loop with no way out, or code waiting for a message, a lock or a wake-up that never comes." and, for a test file, a second paragraph such as "These hadn't finished: answer_is_42." A `unit` check doesn't know its tests' names beforehand, so it shows only the ones that finished.
    - After every run. Whatever is still in cargo's group once cargo has exited is killed and reaped too, so a process a test starts outlives the run only if it leaves the group. The engine reads each pipe for at most two seconds after cargo exits, so a process that did leave and holds the output open can't hold up a check. Before, that was reported as a timeout.
    - Signals. Out of the engine's own group, cargo no longer gets the terminal's signals. So the engine keeps a list of the live groups. `rusty verify` handles SIGINT, SIGTERM and SIGHUP, and `rusty serve` SIGTERM and SIGHUP: on any of them it kills every group in the list and exits with 128 plus the signal. Ctrl+C in `serve` keeps its graceful shutdown and kills the groups as it starts. A SIGHUP that was already ignored at start-up, as under `nohup`, stays ignored. The engine finds that out by having `sh` send itself SIGHUP, since reading the setting directly needs `unsafe`.
    - Output. Each pipe keeps its first and last 4 MiB. Anything between is cut on whole lines and replaced by a line such as "[16777216 bytes of output were cut here]", so libtest's list of tests and its summary both survive a test that writes in a loop.
    - Regression checks. A baseline run that was stopped counts as failing on the original code, which it should, whatever its rows say. Two tests with the same name in different modules can make a stopped run's rows look complete.
    - The engine gains `rustix`, with its `process` feature and on Unix only, for the group signals and the reaping, since the workspace forbids `unsafe`.
  - What it doesn't do:
    - It can't keep any test's printed output, the hung test's or a finished one's: libtest prints a failure's details only once every test has finished.
    - `doctest`, `clippy` and `fmt` checks still run under the 10-minute build limit; when that limit stops one, there is no special message and no results so far.
    - The image still has no init process: the engine is PID 1 and reaps only what was in a check's group.
    - On Windows it compiles, and Clippy is clean for `x86_64-pc-windows-gnu`, but nothing runs there. It keeps the old behaviour, stopping cargo only.
    - A SIGTERM, such as `docker stop`'s, now exits at once (before, PID 1 ignored it until Docker's SIGKILL), so a file save in flight is not waited for.
  - `docs/authoring.md` and `docs/api.md` describe the behaviour.
- **Blocking and spinning.** An answer that blocks the thread or spins without waiting can't be stopped by a test. `std::thread::sleep` blocks the runtime's only thread, and a `try_` method with `yield_now` in a loop keeps the runtime busy, so the paused clock never moves and no timeout in the test fires. Only the runner's 30-second stop ends it. That was accepted for the whole level, and every brief whose stage invites such an answer names it and says what the learner will see: Launderette (`std::thread::sleep` in a wash, and a `try_join_next` and `yield_now` loop in stretch 3), Chip shop (`try_send` and `yield_now` in core), and Polite fetcher (the same `try_join_next` loop in core, and `std::thread::sleep` for the backoff in stretch 2). Everything else that could wait for ever is bounded in the tests: an hour on the paused clock, or a real bound on real threads.
- **Real-time bounds.** Egg timer's real bound is five seconds, as designed. Car wash's stretch 2 and Status page's are two seconds: four of Car wash's failing tests run one after another took 20 of the runner's 30 seconds at five, and Status page's worst wrong answer took 30.4 seconds on one CPU. At two, they take 8 and about 14.
- **Launderette:** as designed. The stages build on a `WashError` that gains `Crashed(String)` in stretch 2, carrying the panic message from the `JoinError`, and stretch 3 is a `Launderette` with `new`, `start`, `next_finished` and `close`, so `abort_all` is a call the learner makes. A closed shop must have no task alive a minute later on tokio's clock, which `detach_all` fails. Washes that finished before closing are still handed back, as `abort_all` leaves them.
- **Taxi rank:**
  - The rank is cancel safe by construction (a `std::sync::Mutex` and `Notify`), so the bug in stretch 2 is the dispatcher's own. Its doc comment says so, which narrows the suspects a little; it was left, as the library's real documentation.
  - Stretch 1's cancel is a `oneshot::Receiver<()>`, and a customer who hangs up (drops the sender) counts as cancelling. The brief introduces `oneshot` and `mpsc` in a few sentences and points ahead to Chip shop.
  - Stretch 2 has seven tests: the seventh catches a dispatcher with no `select!`, which sends taxis out only after each completed call.
  - Stretch 3 has seven tests: the seventh checks that shutting down cancels the token of a customer whose booking has already ended, which pins `child_token` against a fresh token per booking that the office cancels itself.
- **Polite fetcher:** kept as built, third. Its prerequisite is now Taxi rank, and its topics are cut to `semaphore`, `retry-backoff` and `generic-futures`, since Launderette and Taxi rank now cover the other six. Its code is unchanged, but every call in its tests is wrapped in `within_an_hour`: two plausible wrong answers (a `Some(..)` pattern on `join_next` in the `select!`, and collecting through a channel whose sender is still alive) stalled every stage until the runner's stop, and now fail at once with a message. The brief, hints and walkthrough were rewritten to build on the first two challenges, and the hints no longer give the algorithm.
- **Chip shop:**
  - The kitchen is a `Kitchen` with `new(stock)` and `run(self, receiver)`, so stretch 2 adds `now_serving()` and `announcements()` without changing anything stretch 1's tests use. `run` returns `()` until stretch 3, where it returns the orders it cooked and `Shop` wraps it all. The broadcast backlog is four, a power of two, so tokio's rounding doesn't come into it.
  - No `source` check forbids a `Mutex` in stretch 1: the tests give the only `Receiver` to the kitchen and make tills from separate senders, so the state can only live in the kitchen's task.
  - Core's polling `place` (`try_send` and a short `sleep` in a loop) fails because it notices the room a millisecond late. That depends on the order in which two timers due at the same instant fire, so the test says `flavor = "current_thread"` and why, and the brief names the polling forms.
- **Car wash:**
  - Without tokio's `rt-multi-thread`. Nothing uses it: every test runs on a current-thread runtime, and `tokio::spawn` needs `Send` on either flavour. One effect is that `block_in_place`, a wrong answer to stretch 2, doesn't build (E0425, the item gated behind the feature) rather than panicking; the brief quotes it.
  - Stretch 1 has two faults: a guard held across an `.await` in a spawned future, which doesn't build, and one in a future that is never spawned, which builds and is caught by Clippy and a test that tries the lock while the figures go to head office. Dropping the guard with `drop` before the `.await` still gives the same error, because the guard has been borrowed, and the brief says what the learner will see.
  - Stretch 2's tests are plain `#[test]`s that build a current-thread runtime on a thread of their own and wait two seconds of real time. The gantry asks an async attendant for the all-clear, so any answer that blocks the runtime's thread never finishes, and the gantry records whether it ran on one of the runtime's own threads, which rules out `std::thread::spawn` with a channel.
  - A contrived core answer, `spawn_blocking` with a `block_on` inside, hangs to the runner's stop. It is not warned about.
  - Its paused-clock tests are bounded at two hours (`within_two_hours`, "still waiting after two hours for ..."), where every other paused-clock challenge after Launderette uses an hour: a Works wash takes 17 minutes and some tests run several in a row. The brief says so.
- **Bus tracker:**
  - The starter is a small crate in modules (`bus`, `board`), and the solution adds one module a stage (`tracking`, `alerts`, `routes`, `feed`), re-exported from `lib.rs`. That layout is what keeps the two `StreamExt` traits apart: core and stretch 1 use `tokio_stream::StreamExt`, whose `filter` and `take_while` take plain closures and which has `merge`, and stretch 2 uses `futures::StreamExt` for `buffer_unordered`. Both in one module is E0252, or E0034 with `as _`, and the brief and hint 2 say a module that imports only `futures::StreamExt` is the way out.
  - `futures` has its default features off and `std` on. Every stream in and out is `Unpin`, so `next` works without `pin!`, which Egg timer teaches later; the brief says why in two sentences.
  - Stretch 2's lookups in the tests aren't `Send`, so spawning them can't be the answer. Stretch 3's trait is written out as `fn next_position(&mut self) -> impl Future<Output = Option<Position>> + Send`, and a helper in the test file that spawns `track_feed` only builds if the trait promises that.
- **Egg timer:**
  - No `[dependencies]` at all: tokio is a dev-dependency, with `rt-multi-thread` for stretch 1's tests, and `src/lib.rs` forbids `unsafe`.
  - Stretch 1 splits the timer: `EggTimer::new()` returns an `EggTimer` and a `Ringer`, so the tests ring exactly when they choose and the "replace the waker" test is not a race. `EggTimer::start(duration)` is the thread-backed timer the design describes, built on it. Its tokio tests are `multi_thread` and not paused, since a paused clock would move past their bound while the timer's thread slept in real time.
  - `Timed`'s output is `(F::Output, u32)`. `Timed::new` takes an `Unpin` future, and `timed` is a free function that boxes, so the learner writes `Box::pin`. `thread_waker` is public so the unparking waker is tested on its own.
  - Stretch 3 runs a countdown of 10,000 through `block_on`, so a loop that sleeps or waits with a timeout between polls, rather than parking, runs out of time; a 20ms timer must take no more than three polls, which catches busy polling. A test checks that no tokio runtime is running inside `block_on`.
- **Status page:**
  - All its tests run in real time, without `test-util`: reqwest's timeout is a tokio timer, and on a paused clock it fires while a socket is still waiting. Every wait is bounded at two seconds.
  - The client calls `.no_proxy()`, and the brief requires it: reqwest reads `HTTP_PROXY` and `ALL_PROXY`, and doesn't take `NO_PROXY=localhost` to cover 127.0.0.1, so a learner behind a proxy would fail the core without it.
  - Stretch 1 is a `Checker` builder (`new`, `every`, `max_concurrent`, `check_all`, `spawn`). Stretch 2's `/status/{name}` answers 200 for an endpoint that is up and 503 for one that is down or not yet checked, as well as 404 for a name it doesn't know; that 404 test passes on the starter's empty router, and the other five fail.
  - Stretch 3's `run(listener, app, checker, shutdown)` takes the router and the checker's `JoinHandle` rather than a `Checker` and a board, so a test can add a slow route of its own to have a request in flight, and hand in a stand-in checker that takes a while to stop. `main` wires Ctrl-C to the token and calls `run`. Review added tests that a check in flight is dropped when the checker stops, that one slow check holds one slot and not the round, and that a checker that panics makes `run` return an `Err`; stretches 1 and 3 have seven tests each.
  - axum has its `macros` feature on, so the compiler's own note to try `#[axum::debug_handler]` works when a learner follows it. reqwest has its default features off and `json` on, so nothing links a TLS library. The first build compiles about 85 crates; it took 13 to 43 seconds on a Mac with the crates downloaded, and the brief says a minute or two.
- **Progress.** Splitting the levels renamed `l10-issue-quoted-fields` to `l11-issue-quoted-fields`, so progress and a workspace saved under the old id don't carry over, and the old folder is left in `~/feeling-rusty/`. Level 10 was greyed out, so only someone who ran with `--all-levels` had any. `l9-polite-fetcher` keeps its id, so its progress and workspace do carry over, but a workspace is never overwritten: the test files for the stages it had already reached are the old ones, without `within_an_hour`, under the rewritten brief, and only a stage unlocked from now on gets its new test file. Level 9 is now open without the flag, so that workspace is on the normal path. **Reset challenge** on Polite fetcher deletes the workspace and its progress and brings the new tests.
- **Crate versions.** The manifests ask for `tokio = "1"`, `tokio-util = "0.7"`, `tokio-stream = "0.1"`, `futures = "0.3"`, `reqwest = "0.13"`, `axum = "0.8"`, and `serde` and `serde_json` at `1`. During the build, on 2026-12-21 and 22, those resolved to tokio 1.55.0 (tokio-macros 2.7.2), tokio-util 0.7.20, tokio-stream 0.1.19, futures 0.3.34, reqwest 0.13.5, axum 0.8.9 (with hyper 1.13.1), serde 1.0.230 and serde_json 1.0.157, on rustc 1.100.1.
- **The open questions** were settled as proposed: Polite fetcher kept, moved to third and trimmed (above); `tokio-util` for `CancellationToken`, in Taxi rank and Status page; `axum` for the service; streams and async traits together in Bus tracker; Egg timer seventh; and eight challenges.
- **What the tests can't see.** Each is named in the brief or the walkthrough.
  - Launderette: that stretch 1 uses `join!` and `try_join!`, and that stretch 3 uses a `JoinSet`. The tests see timings and results, so spawned tasks would pass stretch 1, and the set is a private field. `#[tokio::main]` is taught only, since the crate is a library.
  - Taxi rank: whether core uses `timeout` or `select!` with a `sleep`, and whether stretch 1 races with `select!` or with another construct. Both are fine, and the walkthrough shows both.
  - Polite fetcher: the semaphore in stretch 1. A pool of worker tasks keeps the same limit and passes; stretch 2's test that a request backing off holds no slot catches it there.
  - Chip shop: a `Mutex` used inside the kitchen's own task, which is harmless. What `send` does with its message when it is cancelled, and `reserve`, are in the walkthrough only.
  - Car wash: whether core removes the `Rc` or swaps in `Arc`, and when `tokio::sync::Mutex` is the right lock. A `std::sync::Mutex` with short sections passes stretch 3 too, and the walkthrough says it's what tokio's docs prefer for plain data.
  - Bus tracker: which adapters stretch 1 uses, only what comes out and when (one test does check that they're lazy); that core uses `ReceiverStream` rather than another way of making a stream; and `dyn Feed`, which is explained with the E0038 it gives, not required.
  - Egg timer: the lost wake-up race in stretch 1, when the timer checks whether it has rung and stores the waker under two separate locks. No test can make the race happen, so the brief says to use one lock and the walkthrough says why. A `block_on` borrowed from another crate would pass stretch 3; the brief asks for `Cargo.toml` to stay free of dependencies. What a runtime adds, and the two tokio flavours, are in the walkthrough only.
  - Status page: the semaphore in stretch 1 (a worker pool passes, though fixed batches don't); `error_for_status` rather than a check of the status code; `MissedTickBehavior::Delay`; `.no_proxy()`, which only fails where a proxy is set; and `main`'s Ctrl-C wiring, since no test runs the binary.
- **The container.** The image needed no change for Level 9. Its pre-fetch runs `cargo fetch` for each starter and again with the solution overlaid, and every crate the level uses is in a starter's `Cargo.toml`. With `CARGO_NET_OFFLINE=true` and `--network none`, Status page's and Bus tracker's solutions, overlaid on their starters, built and passed all their tests in the image (27 and 21), with nothing downloaded, and so did the other six Level 9 solutions.
