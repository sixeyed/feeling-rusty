# Level 9 Implementation Plan

**Goal:** Build Level 9, "Async": seven new challenges round the existing Polite fetcher, ending in the Status page capstone, then mark the level ready.

**Architecture:** Content only, unless Task 1's probes show the engine needs a change. Each challenge is a folder under `content/l9-async/`, proved by `rusty verify`.

**Tech Stack:** Rust with `tokio`, `tokio-util`, `tokio-stream`, `futures`, `reqwest`, `axum`, `serde`, `serde_json`; TOML and Markdown for content; the `test`, `clippy` and `source` checks.

**Spec:** `docs/plans/level-9.md`. Read it first: it has each challenge's theme, kind, topics and four stages, the rules for tests in this level, and the crates. Its "Open questions" are settled as proposed. Also read `docs/authoring.md`, which every challenge must follow, and one finished Level 8 challenge (`content/l8-libraries/energy-bill/`) for the standard of brief, hints and walkthrough.

## Global Constraints

- External crates are allowed, and only those in the spec's "Crates" table, each only in the challenges the table names. Ask for a major version (`tokio = { version = "1", features = [...] }`), never an exact pin. Only the tokio features a challenge needs; `test-util` as a dev-dependency. `reqwest` has `default-features = false` and `json`.
- No tool the learner must install: every stage works with cargo, rustc, clippy and rustfmt.
- Package name = challenge id; `edition = "2021"`; a library crate (Status page also has a `src/main.rs`).
- One core plus three stretches; core 10–20 minutes, 30–50 minutes in all.
- 3–7 tests per stage, descriptive names.
- Level 7's rules in `docs/authoring.md`, "Tests that involve crates", apply: deterministic, no network beyond `127.0.0.1`, nothing timed, no process environment variable or working directory changed by a test.
- Any test with a sleep or a timeout in it runs under `#[tokio::test(start_paused = true)]`. No test asserts that something was fast in real time. No `std::thread::sleep` in a test except where a stage is about blocking, and then bounded.
- A test that could hang is bounded: under a paused clock by `tokio::time::timeout`, on real threads by a real five-second bound that only a hang can reach. A hanging learner solution must fail the stage, not stall the runner.
- A test that depends on the runtime's flavour says so in its attribute (`flavor = "current_thread"` or `"multi_thread"`), and the brief says why.
- A test that needs HTTP starts its own listener on `127.0.0.1:0` and reads the port back. No fixed port.
- A stage's tests finish in a few seconds once the crates are built.
- Exactly three hints per stage, graded, to the standard in `docs/authoring.md`. Hint 3 doesn't list every step or state the conclusion.
- Walkthrough 150–350 words per stage plus code. Its claims about Rust, tokio and each crate are exact, and checked against the current documentation (docs.rs, the tokio tutorial, the Async Book), not from memory. Check the versions cargo resolves today and write for those: axum's route syntax and `serve` API, reqwest's builder, tokio-util's `CancellationToken`.
- The learner has done Levels 1 to 8 and the Level 9 challenges before this one. Anything else a stage needs, the brief introduces. No `unsafe` of the learner's own, no macros of the learner's own.
- The brief names every function, type, trait and signature the tests use, shows a skeleton for each first-of-its-kind construct on something that isn't the exercise, and names every compiler error, lint message and panic message the learner is bound to meet, as the installed rustc and clippy print it.
- Tests use only forms the learner has met by that stage. Test helpers that do more are described in the brief in a sentence.
- A `source` check goes only where one construct is the stage's teaching point and no test or lint can pin it; the stage's brief states it; it accepts every reasonable spelling. One added or dropped during the build is reported.
- A stage's lesson can't be skipped: each is pinned by types in the tests' signatures, by a test, by a lint check, or by a `source` check. The report names the pin for each stage, and anything the tests can't see.
- A write challenge's core has the learner write real code.
- Everything is original; no scenario reuses an existing challenge's (see the titles under `content/`). No emojis. Plain, friendly, direct prose, British spelling.
- `starter/` is rustfmt-clean except deliberately broken code; the solution is clippy- and rustfmt-clean.
- `order` and `prerequisites` as the spec says.
- Leave no `Cargo.lock` or `target/` under `content/`.
- Work on the branch `features/level-9`. Commit by path only (`git commit -m ... -- <paths>`); never push.

## Review Focus

- **A test that passes or fails by timing.** A test on real threads that depends on which task runs first, a paused-clock test where the order of two tasks waking at the same instant is assumed, a multi-thread test of something only true on one thread. Run the solution's tests and the starter's failing tests 30 times each.
- **A hang that stalls instead of failing.** A learner's deadlock, a forgotten sender that keeps a channel open, a future that never wakes. Each stage where the wrong answer hangs is tried with that wrong answer, and the stage fails within the bound with a message that says what happened.
- **A check that passes with the lesson skipped.** `std::thread::spawn` where `spawn_blocking` is the lesson, a `tokio::sync::Mutex` swapped in where shortening the guard is, `Arc<Mutex>` where the channel stage wants one owner, sequential awaits where the stage wants concurrency, a `select!` fixed by luck. Each is pinned, and the pin is reported.
- **Sockets under the engine.** The engine copies the starter into a workspace folder and runs cargo there, on macOS, on Linux in CI and in the container. A test's listener on `127.0.0.1:0`, and a server task that outlives a failed test, must not break the next run.
- **Claims about tooling.** What `select!` drops and when, which tokio methods are cancellation safe, what `JoinSet` does on drop, what a lagging `broadcast` receiver gets, when a future is `Send`, what `async fn` in a trait can't do, what `Pin` and `Unpin` promise, what `with_graceful_shutdown` waits for. Each checked against the documentation for the resolved version.

---

### Task 1: Probes, topics and the guide

**Files:** Modify `content/coverage/topics.toml`, `docs/authoring.md`; the engine under `crates/feeling-rusty/src/` only if a probe fails.

- [ ] Probe the engine with three throwaway challenges in a temporary content directory outside the repo (copy `content/l9-async/polite-fetcher` as a base), run through `cargo run -- --content <tmp> verify` and through the runner's API on a temporary server: (a) a test that binds `127.0.0.1:0` with tokio and makes a request to itself; (b) a stage whose wrong answer hangs for ever with no timeout in the test: record what the runner reports and after how long; (c) a `fix-compile` starter whose only error is `future cannot be sent between threads safely`. Record the results. If the runner doesn't report (b) as a failed stage with its output, or verify refuses (c), stop and report with the output; don't change the engine without saying what and why in the report.
- [ ] Give each of the 21 Level 9 topics a `title` and two or three `links`, in the style of Levels 1 to 8: the tokio tutorial, the Async Book, The Rust Book's async chapter and the std docs first where they have a section, then docs.rs for tokio, tokio-util, tokio-stream, futures, reqwest and axum. Each link teaches that topic at a section anchor where one exists; no two topics that one challenge lists share a link.
- [ ] Check every link: HTTP 200, and any `#anchor` exists in the page.
- [ ] `docs/authoring.md`: a short section, "Tests in an async challenge", with the five rules from the spec's "Tests in this level". Keep the guide's voice; about 10 to 15 lines.
- [ ] `cargo run -- --content content verify` still prints `ok` for every challenge.
- [ ] Commit: "Give the Level 9 topics titles and reading links"

### Tasks 2 to 8: the new challenges

One task per challenge, in order. The spec's table and stage lists say what to build.

| Task | Directory | Id | Kind | Order | `topics` |
|---|---|---|---|---|---|
| 2 | `content/l9-async/launderette/` | `l9-launderette` | write | 10 | `async-await`, `tokio`, `join-set` |
| 3 | `content/l9-async/taxi-rank/` | `l9-taxi-rank` | fix-bug | 20 | `timeout`, `select`, `cancellation` |
| 4 | `content/l9-async/chip-shop/` | `l9-chip-shop` | write | 40 | `tokio-channels` |
| 5 | `content/l9-async/car-wash/` | `l9-car-wash` | fix-compile | 50 | `send-futures`, `locks-across-await`, `spawn-blocking` |
| 6 | `content/l9-async/bus-tracker/` | `l9-bus-tracker` | extend | 60 | `streams`, `async-fn-in-traits` |
| 7 | `content/l9-async/egg-timer/` | `l9-egg-timer` | write | 70 | `futures-and-polling`, `pin-and-unpin`, `async-runtimes` |
| 8 | `content/l9-async/status-page/` | `l9-status-page` | extend | 80 | `reqwest-and-http`, `http-service`, `graceful-shutdown` |

**Files (each task):** create `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`, `starter/` (`Cargo.toml`, `src/`, `tests/core.rs`, `tests/stretch1.rs`, `tests/stretch2.rs`, `tests/stretch3.rs`) and `solution/`.

**Steps (each task):**

- [ ] Write the solution and the four test files first.
- [ ] Derive the starter from the solution for the kind, as `docs/authoring.md` says.
- [ ] Write `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`.
- [ ] `cargo run -- --content content verify --only <id>` prints `ok`.
- [ ] Run the starter's failing tests 30 times and the solution's tests 30 times; record the results and the solution's cold build time.
- [ ] For each stage where a wrong answer hangs, try that wrong answer and record how the stage fails.
- [ ] Run the task's other Review Focus checks and record them, with the pin for each stage's lesson.
- [ ] Check every hint against the standard in `docs/authoring.md`.
- [ ] Commit: "Add the <title> challenge"

**Per-challenge decisions:**

- **Task 2, Launderette:** prerequisites `["l8-shipping-rates"]`. tokio with `macros`, `rt`, `time`. The first challenge with async in it, so the brief explains `#[tokio::test(start_paused = true)]` in the tests in two sentences. core's "sequential takes the sum" and stretch1's "together takes the longest" are pinned by elapsed time on the paused clock (`tokio::time::Instant`). stretch2's tests need a spawned task (a panic inside one wash comes back as an error, not a panic of the caller, which `join!` can't give). stretch3's tests take results in finishing order and check that aborted washes never complete.
- **Task 3, Taxi rank:** prerequisites `["l9-launderette"]`. tokio with `macros`, `rt`, `time`, `sync`; `tokio-util` from stretch3 (in the starter's `Cargo.toml` from the start). A `fix-bug` starter compiles and its core tests fail. Later stages' code ships as undeclared modules, as `docs/authoring.md` says for stretches of `fix-bug` challenges. stretch2's lost message must be lost every time under the tests' paused clock, not sometimes: construct the interleaving exactly.
- **Task 4, Chip shop:** prerequisites `["l9-polite-fetcher"]`. tokio with `macros`, `rt`, `sync`, `time`. core pins backpressure: with a queue of `n`, the `n+1`th `send` doesn't complete until the fryer takes one. stretch1's one-owner design is pinned by the handle's type in the tests' signatures (a `Clone` handle holding only a sender) and, if nothing else can, a `source` check that forbids `Mutex` in the fryer's file. stretch2 covers both a `watch` and a `broadcast` receiver, with the lagged error. stretch3's wrong answer (a sender clone kept alive) hangs: bound it.
- **Task 5, Car wash:** prerequisites `["l9-chip-shop"]`. tokio with `macros`, `rt`, `rt-multi-thread`, `sync`, `time`. `fix-compile`: the starter's core doesn't build, for the one `Send` error, quoted in the brief as rustc prints it. Later stages ship as undeclared modules. stretch1 has `checks = [test, clippy]` with `clippy::await_holding_lock` at `deny` in the crate, and its starter module fails to build or fails clippy for that reason only. stretch2's test runs on `flavor = "current_thread"`: the blocking wash waits on a `std::sync::mpsc` message that only another async task can send, so without `spawn_blocking` (or with any blocking call on the runtime thread) it never finishes and the bounded test fails; `std::thread::spawn` plus a blocking `join` fails the same way, and the report says what happens with `std::thread::spawn` plus an async channel. stretch3 pins the short critical section by a second booking completing while the first car is still in the wash.
- **Task 6, Bus tracker:** prerequisites `["l9-car-wash"]`. tokio, `tokio-stream` and `futures`. An `extend` starter is a working small crate. stretch2 pins the concurrency limit by counting lookups in flight. stretch3's `Feed` trait uses `async fn` for the generic case and the `-> impl Future<Output = ..> + Send` form where a task is spawned; the tests spawn a tracker over a `Feed`, so a trait that doesn't promise `Send` doesn't build. `dyn Feed` is explained, not required.
- **Task 7, Egg timer:** prerequisites `["l9-bus-tracker"]`. tokio as a dev-dependency only, for the early stages' tests; stretch3's tests use only the learner's `block_on`. No `unsafe` anywhere: `Timed<F>` requires `F: Unpin` or holds `Pin<Box<F>>`, and the waker in stretch3 is built with `std::task::Wake` on an `Arc`. core's tests poll by hand with a counting waker (a helper in `tests/`, described in the brief) to pin "wake before returning Pending". stretch1's timer thread is real time: keep its delays to a few milliseconds and bound the test.
- **Task 8, Status page:** prerequisites `["l9-egg-timer"]`. tokio, `tokio-util`, `reqwest` (`default-features = false`, `json`), `axum`, `serde` with `derive`, `serde_json`. An `extend` starter: a small working crate with the types and an empty service. The tests' fake endpoints are a helper in `tests/common/mod.rs` that starts an axum server on `127.0.0.1:0`. stretch1 reuses the semaphore from Polite fetcher. stretch3's test sends a slow request, triggers shutdown, and checks the request still gets its answer, that new connections are refused afterwards, and that the checker task has stopped. Record the cold build time; the brief says the first build takes a minute or two.

### Task 9: Polite fetcher in its new place

**Files:** Modify `content/l9-async/polite-fetcher/challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`; code and tests only where the review below finds a fault.

- [ ] `order = 30`, `prerequisites = ["l9-taxi-rank"]`, `topics = ["semaphore", "retry-backoff", "generic-futures"]`.
- [ ] Read it against Launderette and Taxi rank as built. Trim the brief and walkthrough where they teach what those two now teach, and point back to them by title instead. Keep every signature and behaviour the tests need. Bring hints to the standard in `docs/authoring.md` if they fall short.
- [ ] Review it against this plan's Global Constraints and Review Focus as if it were new; fix what fails, and report what was changed.
- [ ] `cargo run -- --content content verify --only l9-polite-fetcher` prints `ok`.
- [ ] Commit: "Move Polite fetcher to third in Level 9"

### Task 10: Open the level

**Files:** Modify `content/levels.toml` (`ready = true` for level 9), `Dockerfile` (only if the pre-fetch misses a crate), `README.md` (Status: Levels 1 to 9 complete with the challenge count; what Levels 10 and 11 hold), `docs/design.md` and `web/src/components/Home.svelte` where they say which levels are finished, `content/coverage/topics.toml` (remove Level 9's `# not yet covered` line if there is one), `docs/plans/level-9.md` (a checks table as built and an "As built" section).

- [ ] Make the edits; rebuild `web/dist` on Node 26 (`docker run --rm -v "$PWD/web":/web -w /web node:26 sh -c "npm ci && npm run check && npm run build"`, then remove `web/node_modules`).
- [ ] `scripts/check.sh` passes end to end; `rusty verify` reports no uncovered Level 1 to 9 topic.
- [ ] On a temporary server without `--all-levels`, Level 9 is available with eight challenges in order, and Levels 10 and 11 are greyed out.
- [ ] `docker build .` succeeds, and in the image Status page's and Bus tracker's solutions build and pass their tests with `CARGO_NET_OFFLINE=true` and `--network none`.
- [ ] Commit: "Open Level 9"
