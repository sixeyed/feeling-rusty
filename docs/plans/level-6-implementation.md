# Level 6 Implementation Plan

**Goal:** Finish Level 6 with six new challenges leading up to Log crunch, then mark the level ready.

**Architecture:** Content only. Each challenge is a folder under `content/l6-concurrency/`, proved by `rusty verify`. The engine doesn't change. The authoring guide gains the rules for tests that involve threads before the challenges are written.

**Tech Stack:** Rust (std threads, `std::sync`), TOML and Markdown for content; the `test`, `clippy` and `source` checks.

**Spec:** `docs/plans/level-6.md`. Read it first: it has each challenge's theme, kind, topics and four stages, and the rules for tests that involve timing. Also read `docs/authoring.md`, which every challenge must follow.

## Global Constraints

- Std only: no external crates (no `rayon`, `crossbeam`, `parking_lot`).
- Package name = challenge id; `edition = "2021"`; library crate.
- One core plus three stretches; core 10–20 minutes, 30–50 minutes in all.
- 3–7 tests per stage, descriptive names.
- Tests are deterministic: they fail on the starter every run and pass on the solution every run. No test relies on luck, on `sleep` for correctness, or on how many cores the machine has. Where a bug needs a particular interleaving, the test forces it with a `Barrier`, a channel, or a lock it holds.
- A test that could hang (a deadlock, a channel that never closes, a missed wake-up) runs the code on its own thread and waits for the result with a timeout of one or two seconds (`recv_timeout`), failing with a message that says what it was waiting for. No test leaves the runner to hit its 30-second limit.
- A stage's tests finish in a few seconds and use a handful of threads.
- Exactly three hints per stage, graded, to the standard in `docs/authoring.md`.
- Walkthrough 150–350 words per stage plus code. Its claims about Rust are exact.
- The learner has done Levels 1 to 5 and the Level 6 challenges before this one. Anything else a stage needs, the brief introduces. No async, futures or runtimes (Level 8); no `unsafe` and no hand-written `Send` or `Sync` impls (Level 8).
- The brief names every function, type, trait and signature the tests use, shows a skeleton for each first-of-its-kind construct on something that isn't the exercise, and names every compiler error and panic message the learner is bound to meet, as rustc 1.100 prints it.
- Tests use only forms the learner has met by that stage. Test helpers that use threads, barriers or timeouts are described in the brief in a sentence.
- A `source` check goes only where one construct is the stage's teaching point and no test can pin it; the stage's brief states it. One added or dropped during the build is reported.
- A write challenge's core has the learner write real code.
- Everything is original; no scenario reuses an existing challenge's. No emojis. Plain, friendly, direct prose, British spelling.
- `starter/` is rustfmt-clean except deliberately broken code; the solution is clippy- and rustfmt-clean.
- `order` and `prerequisites` as the spec says.
- Leave no `Cargo.lock` or `target/` under `content/`.
- Work on the branch `features/level-6`.

## Review Focus

- **Flaky tests.** Every challenge: the starter's failing tests run 20 times and fail every time for the intended reason; the solution's tests run 50 times and pass every time. A test that passes or fails by timing is a defect, however rarely.
- **Hangs.** A starter that deadlocks or waits forever must fail within two seconds with a clear message, every run, and must not leave threads that keep the test process alive.
- **Bugs safe Rust already prevents.** A data race doesn't compile, so a "lost update" bug has to be a logic race: a check and an action under two separate lock acquisitions, forced by the test. A challenge must not claim a bug that can't happen.
- **A stage whose lesson can be skipped.** A `Mutex` where an atomic is the lesson, a clone where `Arc` is the lesson, a spin loop where `Condvar` is the lesson, `Arc` where scoped threads are the lesson. Each pinned by types in the tests' signatures, by a test, or by a `source` check.
- **`Ordering`.** Atomics are taught with `SeqCst` and an honest sentence about the others; no claim about `Relaxed` being "fine here" unless it is argued correctly.

---

### Task 1: Authoring guide and topics

**Files:** Modify `docs/authoring.md`, `content/coverage/topics.toml`.

- [ ] `docs/authoring.md`: add a short section, "Tests that involve threads", with the rules from the spec's "Tests that involve timing" and this plan's Global Constraints: deterministic; force interleavings, never sleep for correctness; anything that could hang waits with a timeout and a message; a few seconds, a handful of threads; run the starter's failing tests 20 times and the solution's 50. Keep the guide's voice; about 12 to 18 lines.
- [ ] `content/coverage/topics.toml`: move the `rayon` topic from Level 6 to Level 7 (change its `level` and move the entry into Level 7's backlog, below that level's `# not yet covered` line, next to `external-crates` or the closest neighbour). Then give each of the 14 remaining Level 6 topics a `title` and two or three `links`, in the style of Levels 1 to 5: The Rust Book first where it has a section, then std docs, Rust by Example, the Reference or the Nomicon's safe-Rust chapters; each link teaches that topic at a section anchor where one exists; no two topics that one challenge will list share a link.
- [ ] Check every link: HTTP 200, and any `#anchor` exists in the page.
- [ ] `cargo run -- --content content verify --only l6-log-crunch` prints `ok`.
- [ ] Commit: "Add thread-test rules to the authoring guide and links for the Level 6 topics"

### Tasks 2 to 7: the challenges

One task per challenge, in order. The spec's table and stage lists say what to build.

| Task | Directory | Id | Kind | `topics` |
|---|---|---|---|---|
| 2 | `content/l6-concurrency/pizza-ovens/` | `l6-pizza-ovens` | write | `threads`, `join-handle`, `move-closures`, `closures` |
| 3 | `content/l6-concurrency/call-centre/` | `l6-call-centre` | fix-compile | `send-and-sync`, `arc`, `scoped-threads`, `rc` |
| 4 | `content/l6-concurrency/box-office/` | `l6-box-office` | fix-bug | `arc-mutex`, `rwlock`, `arc` |
| 5 | `content/l6-concurrency/harbour/` | `l6-harbour` | write | `mpsc-channels`, `threads`, `move-closures` |
| 6 | `content/l6-concurrency/canal-lock/` | `l6-canal-lock` | fix-bug | `deadlocks`, `condvar-and-barrier`, `arc-mutex` |
| 7 | `content/l6-concurrency/toll-booth/` | `l6-toll-booth` | refactor | `atomics`, `once-and-lazy-lock`, `thread-local` |

**Files (each task):** create `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`, `starter/` (`Cargo.toml`, `src/`, `tests/core.rs`, `tests/stretch1.rs`, `tests/stretch2.rs`, `tests/stretch3.rs`) and `solution/src/`.

**Steps (each task):**

- [ ] Write the solution and the four test files first.
- [ ] Derive the starter from the solution for the kind, as `docs/authoring.md` says.
- [ ] Write `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`.
- [ ] `cargo run -- --content content verify --only <id>` prints `ok`.
- [ ] Run the starter's failing tests 20 times and the solution's tests 50 times; record the results.
- [ ] Run the task's other Review Focus checks and record them.
- [ ] Check every hint against the standard in `docs/authoring.md`.
- [ ] Commit: "Add the <title> challenge"

**Per-challenge decisions:**

- **Task 2, Pizza ovens:** prerequisites `["l5-highlighter"]`. No shared state: each thread owns its orders and returns its result through the handle. The panic in stretch3 is a deliberate one in test data (an order the oven can't bake), and the brief says the panic message appears in the test output although the test passes.
- **Task 3, Call centre:** prerequisites `["l6-pizza-ovens"]`. Stretch code ships as undeclared `src/stretchN.rs`. stretch2 ends with code that doesn't need mutation after all (the fix is to stop sharing a `RefCell`, or to give each thread its own data), and points forward to Box office for the lock. stretch3 has `checks = [test, source needs "thread::scope" in src/stretch3.rs, message "Borrow with thread::scope"]`.
- **Task 4, Box office:** prerequisites `["l6-call-centre"]`. The stretch1 bug is two lock acquisitions (check, then sell); the test forces the interleaving with a `Barrier` or a hook the code calls between the two. Poisoning in stretch2 is shown with a thread that panics while holding the lock, on purpose, in the test.
- **Task 5, Harbour:** prerequisites `["l6-box-office"]`. The stretch2 bug (an extra `Sender` kept alive, so the loop never ends) must be reached through a test with a timeout.
- **Task 6, Canal lock:** prerequisites `["l6-harbour"]`. Every test in this challenge runs the code under a timeout. The core deadlock is forced, not left to chance: the two threads each take their first lock, meet at a `Barrier`, then try for the second.
- **Task 7, Toll booth:** prerequisites `["l6-canal-lock"]`. One source file per stage. core has `checks = [test, clippy, source forbids "Mutex" in src/lib.rs, message "Count with an atomic, not a Mutex"]`; stretch3 has `checks = [test, source needs "thread_local!" in src/stretch3.rs, message "Give each thread its own with thread_local!"]`. The starter is correct code that passes its tests; each stage starts red through its check or a signature the tests pin.

### Task 8: Log crunch as the capstone

**Files:** Modify files under `content/l6-concurrency/log-crunch/`.

- [ ] Read the six new challenges' briefs and walkthroughs, then Log crunch's.
- [ ] Set `order = 70`, `prerequisites = ["l6-toll-booth"]`.
- [ ] Cut from Log crunch's briefs and walkthroughs what the earlier challenges now teach, replacing each with a one-line pointer back. Keep every signature and every test unless a stage is now too easy; if one is, raise it by adding within the same API, and say why in the report.
- [ ] Check its tests against the Global Constraints for timing (deterministic, timeouts on anything that could hang) and fix any that don't meet them.
- [ ] Check every hint against the standard and fix any that break it.
- [ ] `cargo run -- --content content verify --only l6-log-crunch` prints `ok`; solution tests 50 times.
- [ ] Commit: "Make Log crunch the Level 6 capstone"

### Task 9: Open the level

**Files:** Modify `content/levels.toml` (`ready = true` for level 6, description brought up to date), `README.md` (Status: Levels 1 to 6 complete, 41 challenges; Levels 7 to 9 have one each), `content/coverage/topics.toml` (remove Level 6's `# not yet covered` line), `docs/plans/level-6.md` (checks table and an "As built" section).

- [ ] Make the edits.
- [ ] `scripts/check.sh` passes end to end, three times in a row; `rusty verify` reports no uncovered Level 1 to 6 topic.
- [ ] On a temporary server without `--all-levels`, Level 6 is available with seven challenges in order.
- [ ] Commit: "Open Level 6"
