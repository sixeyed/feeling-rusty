# Writing a challenge

A challenge is a directory under `content/<level-dir>/<slug>/`. Level dirs: `l1-foundations`, `l2-ownership`, `l3-types`, `l4-traits-iterators`, `l5-lifetimes-pointers`, `l6-concurrency`, `l7-ecosystem`, `l8-libraries`, `l9-async`, `l10-advanced`, `l11-maintainer`.

```
content/l1-foundations/parking-meter/
  challenge.toml
  brief.md
  hints.md
  walkthrough.md
  starter/            a complete cargo project: Cargo.toml, src/, tests/
    tests/core.rs
    tests/stretch1.rs
    tests/stretch2.rs
    tests/stretch3.rs
  solution/           overlay: only the files that differ from starter (usually src/*)
  history/            optional: the repository's past, as patches (see history/ below)
```

## The shape of a challenge

- One core exercise plus three stretches. Core is 10–20 minutes for someone at that level; all four stages together are 30–50 minutes.
- Stage ids are fixed: `core`, `stretch1`, `stretch2`, `stretch3`.
- Each stretch builds on the same code and adds something genuinely new (a new requirement, an edge case that forces a redesign, a more idiomatic API). Not "the same again with bigger numbers".
- Everything is original. Do not reproduce exercises, examples, or text from any book or course.
- British or American spelling is fine; be consistent within a challenge. Plain, friendly, direct prose. No emojis.

## challenge.toml

```toml
id = "l1-parking-meter"          # level prefix + slug; unique
title = "Parking meter"
level = 1
kind = "write"                   # write | fix-compile | fix-bug | refactor | extend | issue (capstone is reserved)
summary = "Turn coins into parking time with integer maths that can't overflow."
estimate_minutes = 40
topics = ["integers", "arithmetic", "checked-ops", "formatting"]   # kebab-case
prerequisites = []               # challenge ids, advisory
order = 1                        # position within the level; default 100, ties sorted by id
learner_adds = []                # crates the learner adds to Cargo.toml in the core stage; default none

[[stage]]
id = "core"
title = "Coins to minutes"

[[stage]]
id = "stretch1"
title = "Refuse to overflow"

[[stage]]
id = "stretch2"
title = "..."

[[stage]]
id = "stretch3"
title = "..."
```

`learner_adds` is for a `write`, `fix-bug` or `issue` challenge whose first lesson is adding a crate (verify fails it on any other kind, where it would mean nothing), so the starter's `Cargo.toml` leaves it out and the core tests can't build until the learner adds it. `rusty verify` then accepts a core build that fails, as long as every error is an unresolved import or path (E0432 or E0433) naming one of the listed crates (a hyphen in a package's name counts as the underscore rustc uses). It then adds the crates with the solution's `Cargo.toml` and checks that the core tests build and fail, as any other starter's must; and a starter whose core builds despite `learner_adds` fails, since the key would be wrong. Only the core stage is checked this way; crates a later stage asks for need no listing, since verify builds later stages only with the solution.

A stage's checks default to `[{ kind = "test" }]`, which runs `cargo test --test <stage id>`. Override with a `checks` array on the stage when needed:

```toml
[[stage]]
id = "stretch3"
title = "Make it idiomatic"
checks = [
  { kind = "test" },
  { kind = "test", target = "stretch3_serde", features = ["serde"] },   # cargo test --test stretch3_serde --features serde
  { kind = "test", target = "stretch3_bare", no_default_features = true },   # cargo test --test stretch3_bare --no-default-features
  { kind = "clippy" },                              # cargo clippy --all-targets -- -D warnings must be clean
  { kind = "fmt" },                                 # cargo fmt --check must pass
  { kind = "doctest" },                             # cargo test --doc must pass, with at least one doc test
  { kind = "unit" },                                # cargo test --lib must pass, with at least one test in the library (src/lib.rs or its modules)
  { kind = "regression", test = "regression" },     # learner writes tests/regression.rs; it must FAIL against the pristine starter src and PASS on their code
  { kind = "answer", file = "ANSWER.txt", expect = "3f2a9c" },   # file content, trimmed, case-insensitive
  { kind = "source", file = "src/lib.rs", needs = ["HashSet"], message = "Store the guests in a HashSet" },   # the file uses every `needs` and no `forbids`, comments aside
  { kind = "miri" },                                # cargo +<pinned nightly> miri test --test <stage id>: no undefined behaviour; takes target and features as test does
  { kind = "miri", target = "stretch3_ub", starter_fails = true },   # verify also checks Miri finds undefined behaviour in the starter
  { kind = "deny" },                                # cargo deny --offline check licenses bans sources, with the workspace's deny.toml
  { kind = "deny", checks = ["bans"] },             # only the checks named, from licenses, bans and sources
]
```

A `test` check's `target` names another file in `tests/` to run in place of `tests/<stage id>.rs`, and its `features` are turned on for both the build and the run; each `test` check is its own row in the runner, titled with its features (or, without features, its file), and its file arrives in the workspace with its stage. A target can also be a file the learner writes: leave it out of `starter/tests/` and put it in `solution/tests/` with at least one test. Only a file named by `target` can be one: a stage's own `tests/<stage id>.rs` must be in the starter, and verify fails it if only the solution has it. Until the learner creates it, its row fails and asks them to. Any `test` check, whatever its target, fails if no test that isn't ignored ran, even when the run succeeded. A test file that needs a feature must still build without it, since the `clippy` check and verify's lint of the solution run `cargo clippy --all-targets` with the default features: start it with `#![cfg(feature = "serde")]`, so without the feature it builds to an empty test binary rather than failing on the items the feature adds. With `no_default_features = true` the build and the run get `--no-default-features` as well (and `features`, if any, on top), and the row is titled "Tests with no default features". In a workspace, that turns off only the root package's own defaults: a member the root depends on keeps its default features unless the root's dependency on it says `default-features = false`. A `miri` check takes the same key.

A check takes only the keys its kind has: verify fails a check with a key it doesn't take, whether misspelt (`nodefault`) or belonging to another kind (`features` on a `clippy` check), since loading would ignore it and the check would run without it.

Checks run in the order listed. A `clippy` check only runs once the checks before it pass, and shows "Runs once the checks above pass" until then, so list `clippy` after `test`. A `regression` check shows as two rows in the runner: the test failing on the original code, and passing on the learner's. On the original code it counts as failing only when one of its tests failed there, or the run was stopped for taking too long; a run that crashes without a failed test (an abort, a stack overflow) or runs no test caught nothing.

A `miri` check runs a stage's tests under [Miri](https://github.com/rust-lang/miri), with the nightly pinned in the repo's `miri-toolchain` file, and fails when Miri finds undefined behaviour, showing Miri's report. Miri stops the test binary at the first undefined behaviour, so that test fails and the ones after it show as not run. Like `clippy`, it runs only once the checks before it pass, so list it after the stage's `test` check. Where the nightly, its `miri` component or `rust-src` isn't installed, the check is skipped, and the runner shows the `rustup toolchain install` command that adds them. A skipped check neither fails nor passes the stage, so a stage must have at least one check that is neither `miri` nor `deny`, and verify fails one that doesn't. Where Miri can't build its own copy of the standard library (its first run for a toolchain, offline, with no crates cached), the check is skipped too, with the `cargo +<pin> miri setup` command to run once online; code that builds on stable but not on the nightly is still a build error, and says so. Miri runs code many times more slowly than a normal test run, and its limit is 300 seconds rather than 30: keep the tests it runs small (one test with 80,000 allocations took 201 seconds), and its message for a stopped run says so. Miri also isolates the program from the machine: a test that reads a file (`fs::read_to_string`; `include_str!` is fine, it's read at compile time) or uses `SystemTime::now` stops with "unsupported operation: ... not available when isolation is enabled", and its help tells the learner to set `MIRIFLAGS`, which the runner removes; environment variables are empty under it, so `env::var` finds nothing; and it can't call most foreign functions. Keep such tests out of the file a `miri` check runs (give it a `target`), or mark them `#[cfg_attr(miri, ignore)]`. A `miri` check never makes a stage: verify requires the starter to fail each stage that has one with its `miri` checks left out (the core stage, as always, and any later stage with a `miri` check), since a stage that only Miri fails on the starter could be passed unchanged wherever Miri is missing. Pin such a stage with a test, a lint or a `source` check as well. With `starter_fails = true`, verify also runs the check alone on the starter, with every stage's test files, and fails the challenge unless Miri itself reports something there: "Undefined Behavior" (data races and Stacked or Tree Borrows violations are reported that way too), "memory leaked" or "a thread deadlocked", not a failed assertion, an unsupported operation, the time limit or an abort ("abnormal termination"), which an ordinary run sees too: a bug that shows only as one of those can't use `starter_fails`. A stage with `starter_fails` also needs an ordinary check that fails on the starter on its own account, a failing test, lint or `source` check, not a build error or a check waiting on one: a starter's stage tests that don't build say nothing about the bug only Miri sees, and once the learner makes them build, a learner without Miri could pass the stage with the bug still in. The same goes for any stage whose code sits in a module the starter doesn't declare yet: its tests fail to build on the starter, so it needs a check that still fails once the module is declared, usually a `source` check on that file. Verify runs `miri` checks when the nightly is installed and says how many it skipped when Miri didn't run, for either reason; CI installs it, and so does `scripts/check.sh`. To bump the nightly, change `miri-toolchain` (the Dockerfile and CI read it too) and run verify.

A `deny` check runs [cargo-deny](https://embarkstudios.github.io/cargo-deny/) in the workspace, `cargo deny --offline --config deny.toml check licenses bans sources`, and fails with cargo-deny's own report (its paths shown relative to the workspace). `checks` names the checks to run, from `licenses`, `bans` and `sources`, all three when it's left out; `advisories` is refused when the challenge loads, since it needs the advisory database, which the runner never downloads. It reads the `deny.toml` at the root of the workspace and nowhere else; without one the check fails and says the file is missing (cargo-deny itself would quietly fall back to a default that allows no licence). It builds nothing, so it doesn't wait for the checks before it. Everything in the graph is checked, the workspace's own crates included, so each one needs a `license`. Use only path dependencies, so it works offline; two versions of one path crate can only sit outside the workspace, so put them in a folder the root's `[workspace]` has in `exclude`. Where cargo-deny isn't installed the check is skipped, with the `cargo install --locked cargo-deny@<pin>` command, and follows `miri`'s rules: a stage needs a check that is neither `miri` nor `deny`, and verify requires the starter to fail each stage that has one with those checks left out. Where it is installed, verify also runs each `deny` check alone on the starter, with every stage's files, and fails the challenge if it passes there. That rule doesn't pin a policy: `deny.toml` is the learner's file, like the rest of the workspace, and cargo-deny passes whatever policy it holds, so `[licenses] allow` listing every licence in the graph, or an empty `[bans]`, passes too. A stage that teaches a policy pins it as well, with a test or, as a nudge, a `source` check on `deny.toml`, such as `forbids = ["GPL-3.0-only"]` for a licence it must not allow or `needs` for a ban it must add. A `source` check reads `deny.toml` as text, not TOML: `#` comments aren't removed, so a forbidden licence the learner names in a comment fails it, and `needs` must allow for every spacing TOML allows, so keep its patterns short (a crate's name in quotes, say, rather than a whole table entry). Say in the brief what the check looks for. Don't let a `source` check be the only thing that holds the policy: a `/*` in one of the learner's `#` comments hides everything after it (see `source` above), so pin what matters with a test that reads `deny.toml` too. It counts the `deny` checks it skipped, as for `miri`. The release is pinned in `cargo-deny-release` with the SHA-256 of its Linux binaries; the image installs it, and so does CI (`scripts/install-cargo-deny.sh`), and `scripts/check.sh` fails if cargo-deny isn't installed.

A `source` check reads one file in the learner's workspace: every string in `needs` must appear in it and none in `forbids` (give at least one of the two). Comments are removed and runs of whitespace count as one space before matching, and a pattern that starts or ends with a letter, digit or `_` only matches whole words there, so `match` doesn't match `matches!`. The `message` is the check's title in the runner: one short imperative sentence, no full stop. `rusty verify` fails a `source` check that already passes on the starter. Use it only where the exact construct is the stage's teaching point; say the requirement in the brief; stages with several good answers stay unchecked. A `source` check on `Cargo.toml` matches text, not TOML (a `#` comment isn't removed, and `a=b` and `a = b` are different text), so it's only a nudge, and its patterns must allow for every spacing TOML allows. The comments removed are Rust's, `//` to the end of the line and `/* */`, nested, in any file, TOML included; only a double-quoted string is kept as it is. So in a TOML file a `/*` with no `*/` after it, in a `#` comment or a single-quoted string such as `'vendor/*'`, hides the rest of the file from the check, and a `//` in either hides the rest of its line.

## Markdown files

`brief.md`, `hints.md` and `walkthrough.md` are each split into stages with marker lines:

```markdown
Intro text shown above all stages (brief.md only): the scenario, in two or three sentences.

<!-- stage: core -->
What to build for this stage. Name the exact functions/types and signatures the tests expect.
Show one or two example calls and results.

<!-- stage: stretch1 -->
...
```

- **brief.md**: say precisely what to implement, including signatures. The learner should never have to read the tests to find out the function name. Introduce a concept the stage needs in a few sentences, with a skeleton on something that isn't the exercise; keep the reasoning for the walkthrough.
- **hints.md**: exactly three hints per stage, separated by a line containing only `---`, written to the standard in *Hints* below.
- **walkthrough.md**: per stage, the "working it out": the reasoning, the stage's solution code in a ```rust block, and what the alternatives or common mistakes are. This is where the teaching happens. 150–350 words per stage plus code.

## Hints

The three hints for a stage are graded: each one gets a stuck learner a little further, and none of them does the work.

- **Hint 1** is a nudge: what to think about.
- **Hint 2** names the concept or the std item.
- **Hint 3** gives the place (which function, impl or line) and the approach.

Each hint adds something to the one before. If hint 3 only says hint 2 again more loudly, the hints don't grade.

Hint 3 never contains a function body, a finished line or expression, an iterator chain, or the whole algorithm in prose. A sentence that lists every step in order is the algorithm, even with no code in it. In a `refactor`, hint 3 may say which loop becomes which kind of step, never the chain. In a `fix-compile`, it may say which line the fix goes on and what kind of change it needs, never the corrected line. What hint 3 may not contain, hints 1 and 2 may not either.

A hint can fail the other way too. Level 4 had a hint 3 cut down to "it is one decision on that old value", which no longer told a stuck learner where to look: hint 3 always names the place. In a stage with several functions, it names each place, and spends the approach on the hardest one.

A test for both failures: after hint 3, the learner should know which function to open and what kind of thing to write there, with every line still left for them to work out.

An example from Paint mixer's stretch2, where the learner writes `FromStr` for `Rgb`, and the brief lists three checks on text like `#ff8800`, in order, each with its own error. Both versions of hint 3 also say where the impls go; this is the part about `from_str`. It fails:

> In `from_str`, take the three rules one at a time, each ending in an early `return Err(...)` or a `?`: `strip_prefix` for the hash, a `for` loop over the characters after it for the digits, `len()` for the count. Only after all three pass, slice out the three pairs and read each with `from_str_radix`.

It is the algorithm, step by step, with the tool for each step. This one passes:

> `from_str` takes the brief's three rules in the brief's order, and each one that fails leaves the function at once with its own variant; nothing is sliced or read as a number until all three have passed.

It points at the brief for the steps instead of restating them, and gives the place and the approach.

## starter/

- A normal cargo project. Package name = the challenge id. `edition = "2021"`. Prefer a library crate (`src/lib.rs`) so tests can call it.
- The starter must contain everything the learner shouldn't have to invent: `Cargo.toml` with any dependencies, the test files, and skeleton code.
- For `write`: `src/lib.rs` has a short doc comment and the core stage's signatures with `todo!()` bodies, so it compiles and the core tests fail at run time. Later stages' items are NOT stubbed — the brief gives the signature and the learner writes it.
- For `fix-compile`: the code is complete but does not compile; the errors are the lesson.
- For `fix-bug`: compiles, core tests fail.
- For `refactor`: compiles and core tests pass *except* the stage has a `clippy` check or tests that pin the new API. (Core must not be already green.)
- For `extend` / `issue`: a realistic small multi-module crate. `issue` challenges include `ISSUE.md` in the starter, written like a real bug report.
- `tests/<stage id>.rs`: integration tests for that stage only. 3–7 focused tests each, with descriptive names (`rejects_negative_amount`), because the names are shown in the UI. A stage's tests are only copied into the learner's workspace when the stage unlocks, so they may use items that don't exist yet. Tests for one stage must keep passing after later stages are done.
- Shared test helpers go in `tests/common/mod.rs`.
- External crates are fine from level 7 up. Levels 1–6 are std only. Network access must never be needed at test time; spin up a local listener inside the test instead.
- Tests must be deterministic and finish in a few seconds; for threads, see *Tests that involve threads* below.

### Tests that involve threads

A test that passes or fails by timing is a defect, however rarely, because a learner who sees it once stops trusting every red test. So:

- Tests fail on the starter every run and pass on the solution every run.
- Never `sleep` to make something happen in order, and never depend on the number of cores; neither is the same on the learner's machine. Where a bug needs a particular interleaving, force it with a `Barrier` both threads wait at, a channel message, or a lock the test holds.
- Safe Rust has no data races, so a "lost update" bug has to be a logic race: a check and an action under two separate lock acquisitions. Don't build a challenge around a bug that can't happen.
- Anything that could hang (a deadlock, a channel that never closes, a missed wake-up) runs on its own thread, and the test waits for the result with a timeout of a second or two, failing with a message that says what it was waiting for. The runner's 30-second limit is not a test.

```rust
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// Runs `work` on a thread of its own and waits up to two seconds for its
/// answer, so a test that would wait for ever fails quickly instead.
pub fn within_two_seconds<T: Send + 'static>(
    waiting_for: &str,
    question: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    match receiver.recv_timeout(Duration::from_secs(2)) {
        Ok(answer) => answer,
        Err(RecvTimeoutError::Timeout) => {
            panic!("still waiting after 2 seconds for {waiting_for}: {question}")
        }
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the thread running {waiting_for} panicked before answering")
        }
    }
}
```

- To reach a moment inside the learner's code, give the function a hook parameter (`between: impl Fn()`, `ready: fn()`), say in the brief where it must be called, and have the test's hook wait at a `Barrier` or probe with `try_lock`. Where the thing to prove is that something does not happen, a bounded wait is the only tool: make it one a correct solution always passes, and say so in the brief.
- A stage's tests finish in a few seconds and use a handful of threads.
- Before a challenge is done, run the starter's failing tests 20 times and the solution's tests 50 times; a flaky test shows up in repetition, not in one run.

### Tests that involve crates

From Level 7 up a starter can depend on crates from crates.io. There's no `Cargo.lock` in the starter, so the learner builds against whatever versions are current, not the ones you tested with.

- Ask for a major version (`chrono = "0.4"`), never an exact pin, and turn off default features the challenge doesn't need where that shortens the first build.
- A brief that tells the learner to `cargo add` a `0.x` crate gives the version (`cargo add rand@0.10`): without it, `cargo add` takes the newest release, and for a `0.x` crate the next minor release is a breaking one.
- Use only the crates the challenge's stages are about. Every stage works with cargo, rustc, clippy and rustfmt; anything else (`criterion`, `cargo-semver-checks`, a debugger) is named in the walkthrough or the reading links, never required. The `miri` and `deny` checks are the exceptions, and are skipped where Miri or cargo-deny isn't installed.
- No test depends on a crate's exact output across versions. Assert properties: a seeded shuffle is a permutation of its input and the same seed gives the same answer, never a particular order. Don't assert the `Display` text or debug output of a crate's own types.
- No network at test time. Crates download on the learner's first build, and the container image already has every starter's and every solution's crates.
- Nothing is timed. A benchmarking stage tests that the harness reports what it should, never that one version is faster than another.
- The environment is passed in. Tests in one file run on threads of one process, so no test sets an environment variable or changes the working directory. Files a test writes go in a directory of its own under `std::env::temp_dir()`, and the test removes them.
- Loggers are per test. A test that reads log or trace output installs its own collector through a helper in `tests/common/mod.rs`, or in a module of its own under `tests/` (such as `tests/spans/mod.rs`) when the helper can't compile until the learner adds a crate, so tests running side by side don't see each other's lines.

### Tests in a library challenge

From Level 8 a challenge is a library, and some stages check tests the learner writes. The rules in *Tests that involve crates* still apply, and these come on top:

- Property tests must be certain. Where a `regression` check needs the learner's properties to fail on the starter, the starter's bug shows for a large share of inputs, so proptest's default 256 cases find it every run. Before the challenge is done, run that check 50 times against the starter and 50 times against the solution.
- The starter turns proptest's failure persistence off (`failure_persistence: None` in its `ProptestConfig`), and the brief says why: a failing property otherwise saves its case in a file that proptest replays first on every later run, and a stale one replays an old failure against code that's since been fixed. For a property in `tests/props.rs` the file is `tests/props.proptest-regressions`, beside the test; the `proptest-regressions/` directory proptest's book describes, next to `src/`, is only for properties inside `src/`. Never commit either under `content/`.
- A learner's tests are checked for red then green, not for quality. A `regression` check proves they fail before the code is written and pass after; it can't tell a thorough test from a thin one, so our own tests check the behaviour, and the brief says what the learner's tests are for.
- `#[non_exhaustive]` and a sealed trait change nothing inside the crate. Files in `tests/` are a separate crate and see the effect, but a test can't assert that code fails to compile, so those stages use a `compile_fail` doc test, and the stage's tests pin the rest. A lint the test file denies can make the effect a build error: with `#![deny(unreachable_patterns)]`, a `match` on the enum with a `_` arm only builds once the enum is `#[non_exhaustive]`, and with `#![deny(unfulfilled_lint_expectations)]`, a call under `#[expect(deprecated)]` only builds once the function is deprecated. What no build shows, such as an attribute on a struct or how a trait is sealed, the tests read from `src/` as text, as Shipping rates' do.
- The MSRV isn't run, because nothing installs an older Rust. Clippy's `incompatible_msrv` lint stands in for it, and the brief says so.
- A snapshot is a file in the challenge that the learner edits. No test depends on a tool or an environment variable to accept one.
- A `source` check can't see documentation: comments are removed before it matches, `///` and `//!` doc comments included. To pin what the docs say, the stage's tests read `src/` or `README.md` as text and look for it, as Planting plan's do. Such a test accepts every reasonable spelling of what it looks for (an intra-doc link in each of the forms rustdoc reads, with or without backticks; a code fence's attributes in any order; the docs moved into a module), says what's missing in its failure message, and the brief describes what it reads in a sentence.
- In a challenge with a member crate, verify's clippy runs from the root, so it lints the member's library, which the root package builds, but not the member's own unit tests. Lint those yourself with `cargo clippy --workspace --all-targets -- -D warnings` on the solution.
- Where a check can't tell the lesson from a shortcut that passes it, the brief says plainly what is taught but not checked, so the learner knows the stage asks for more than the runner can see.

### Tests in an async challenge

From Level 9 the tests run on tokio. The rules in *Tests that involve crates* and *Tests that involve threads* still apply, and these come on top:

- Time is paused. Any test with a sleep or a timeout in it runs under `#[tokio::test(start_paused = true)]`, so durations are exact and nothing waits in real time. A paused clock needs the current-thread runtime, which is `#[tokio::test]`'s default, and the `test-util` feature as a dev-dependency. Measure with `tokio::time::Instant`, never assert that something was fast, and don't assume which of two tasks runs first when both wake at the same instant. A test that touches a socket runs in real time instead: with the clock paused, a client's timeout fires while the socket is still waiting.
- A hang fails, it doesn't stall. Wrap anything that could wait for ever in `tokio::time::timeout`: under a paused clock the runtime moves time on whenever every task is waiting, so the timeout fires at once; the test then fails with a message that says what it was waiting for. A test on real threads (a blocking call, a waker fired from another thread) gets a real bound of two to five seconds, which only a hang can reach; keep it short enough that a file of failing tests, run one after another, finishes well inside the runner's 30 seconds.
- An answer that blocks the thread (`std::thread::sleep`) or spins without waiting (a `try_` method and `yield_now` in a loop) stops the paused clock, and every timeout with it, so no test can stop it. Only the runner's stop ends it. The brief names each such answer the stage invites and says the learner will see the stage stopped after 30 seconds. The runner's 30-second stop is a last resort, not a test: it kills cargo, the test binary and anything else in their process group, reports the stage as failed, keeps the result of each test that had finished, and lists the file's other tests as not run. No test's printed output survives, since libtest only prints it once every test has finished. After every run, stopped or not, whatever a test started is killed too, unless it left cargo's process group.
- The runtime's flavour is stated. A test that depends on one thread or on several says so in its attribute (`flavor = "current_thread"` or `flavor = "multi_thread"`), and the brief says why.
- Servers are local. A test that needs HTTP starts its own listener on `127.0.0.1:0` and reads the port back with `local_addr`. Nothing leaves the machine, and no port number is fixed.
- "Not Send" is a compile error. A future that can't cross threads stops `tokio::spawn` from building, so it can't be a test that fails. That lesson is a `fix-compile` stage: the starter doesn't build, and the tests spawn the fixed code.

### Tests in an unsafe or macro challenge

From Level 10 a challenge can have `unsafe` code, FFI and macros. The rules above still apply, and these come on top:

- No result depends on what undefined behaviour does. Code with UB often passes its tests, so a stage about a UB bug is pinned by something defined: a debug assertion in std, a type in a signature, a clippy lint, a `miri` check or a `source` check. A `miri` check never decides a pass on its own, and Miri runs only the few C functions it has its own version of: `strlen` works under it, `qsort` and `abs` stop it with "unsupported operation".
- Every `unsafe` block in a starter or solution has a `// SAFETY:` comment and every `unsafe fn` a `# Safety` section. To make that the lesson, `src/lib.rs` starts with `#![deny(clippy::undocumented_unsafe_blocks, clippy::missing_safety_doc)]` and the stage has a `clippy` check. `undocumented_unsafe_blocks` wants the comment on an `unsafe` block inside an `unsafe fn` too.
- Process-wide state is shared by every test in a file: the panic hook, the global allocator, any `static`. A test that swaps the hook holds a lock for the whole test, which every test in the file that panics also takes, and asserts only after the previous hook is restored. A counting allocator counts per thread, in a `thread_local!` with a `const` initialiser, so it misses allocations on threads the code under test spawns, and it counts any printing done inside the measured closure. The brief says why.
- Miri is slow on allocation-heavy tests, so the files a `miri` check runs stay small.
- When a test binary aborts, crashes or exits part way (a panic out of an `extern "C"` function, a failed "unsafe precondition(s) violated" or null-pointer-dereference check, a double free (usually), a segfault, `process::exit`), the runner says the test run stopped before it finished, names the tests with no result, and fails the check. The tests that finished keep their rows. Only a panic leaves a message: for a panic out of an `extern "C"` function or a failed std check, the output shows the panic message libtest had captured, with the file and line: the learner's own for their panic, the standard library's for a failed std check, before the abort's own report. Other crashes show only the signal, such as "SIGABRT" or "SIGSEGV" (Linux adds the C library's line, such as "free(): double free detected in tcache 2"), and nothing the test printed survives.
- Nothing a hook calls may panic. A `todo!()` reached from inside a panic hook aborts the test binary ("thread panicked while processing panic"), which tells the learner less than a failed assertion, so a starter's stub that a hook calls returns a wrong answer instead.
- A hook that doesn't print replaces libtest's message: a test that fails under it shows an empty row. Restore the previous hook before anything is asserted.
- FFI calls only C library functions already linked on macOS and Linux, such as `strlen`, `malloc` and `free`, declared by hand: no `libc` crate, no C compiler, no `cc`, no `build.rs`. In the 2024 edition the block is `unsafe extern "C"` and an export is `#[unsafe(no_mangle)]`.
- A procedural macro lives in a member crate with `proc-macro = true`, depending on `syn`, `quote` and `proc-macro2` by major version. What must not compile is a `compile_fail` doc test under a `doctest` check; it passes on any compile error, so the stage's tests pin the rest.

### An issue challenge

Level 11's challenges are kind `issue`: the learner picks up someone else's repository and a report, not an exercise. The rules above still apply, and these come on top:

- `estimate_minutes = 60` and `edition = "2021"`, with a core of 15–20 minutes and three stretches.
- The starter is a whole repository: a `README.md` that says what the project does and how its source is laid out, a `CONTRIBUTING.md` that says what a pull request needs, and the `ISSUE.md`, `ISSUES.md` or `REVIEW.md` the challenge turns on, written as the project's maintainers and reporters would write them. The brief says what is wanted, never where the problem is.
- No crate from crates.io. A dependency the story needs is a fictional crate shipped in the challenge as a path dependency. Check every project and crate name against crates.io first (`https://crates.io/api/v1/crates/<name>` answers 404), so none is a real crate.
- Every stage's required checks work with cargo, rustc, clippy, rustfmt and git. A check that needs any other tool, `deny` (cargo-deny) or `miri` (Miri), never decides a pass on its own.
- Nothing is dangerous to build or to push: a suspicious build script only prints, a leaked key is in an invented format that matches no provider's secret-scanning patterns, and nothing uses the network or reads outside the workspace.
- Each starter stands alone. No challenge needs another's answer, and a problem planted in one challenge is absent or already fixed in the others.
- A cargo workspace has a package at its root as well as `[workspace]`: a stage's tests are the root package's `tests/<stage id>.rs`, and the members are its dependencies. `doctest` and `unit` checks see only the root package, and `clippy` lints the members' libraries but not their tests. A member follows `[workspace.lints]` only with `[lints] workspace = true`.
- Dot-folders such as `.github/` arrive in the workspace and the file list. A starter's `.gitignore` replaces the one the app writes, and the file list leaves it out. Such a file must ignore `/target`, or the learner's build output shows in `git status` and a test that asks for a clean working tree fails.
- A repository with a past (bisecting, rebasing, a secret in an old commit) ships it as patches: see *history/* below.
- A test that runs `git` runs it in `CARGO_MANIFEST_DIR` with the user's configuration ignored (`GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`), and asserts only what holds on git 2.39 and later, on macOS and Linux. The runner and verify start every cargo with no `GIT_*` variable in its environment, so a `GIT_DIR` or `GIT_INDEX_FILE` that `rusty` inherited (from a git hook, say) never points a test at another repository.
- An `answer` check's expected value is short and has one spelling: a number, an issue or commit number from a subject line, a crate or function name, or one word from a list the brief gives. Never a commit hash.
- The brief names each command the learner uses for the first time, with an example on something that isn't the exercise, and each error or tool output they will meet, as the installed tool prints it.
- No stage can be passed with its lesson skipped: each is pinned by a test, a lint, an `answer`, a `regression` or a `source` check, and where the checks can't see the lesson, the brief says so.

### Conventions that come up often

- **Stretches of `fix-compile` and `fix-bug` challenges.** Later stages' broken code can't be live from the start, or it would break core. Ship each stretch's code as `src/stretch1.rs` (and so on) *without* declaring the module, and have that stage's brief say "add `pub mod stretch1;` to `lib.rs`". Until the learner adds the line the stage's tests fail with an unresolved import; once they add it, earlier stages stop compiling until the new module is fixed. Say so in the brief. `cargo fmt` doesn't reach undeclared modules, so format them by hand with `rustfmt`.
- **Stubs.** Write `todo!("add up the coins in {coins:?}")` rather than a bare `todo!()`: using the parameters avoids unused-variable warnings, and the panic message tells the learner what to do.
- **Formatting.** Everything in `starter/`, tests included, must be rustfmt-clean, except code that is deliberately broken. Starters need not be clippy-clean when the clumsy code is the point.
- **Idiomatic versus the learner's level.** The solution may only use what the learner has met by that challenge. Levels 1 and 2 have loops and `match`; `?` arrives in Level 3's Vending machine, closures you write yourself in Level 4's Sale day (a one-line closure passed to `Option::map` is fine earlier), iterator chains in Race results, and trait objects, `Box` and lifetime annotations in Level 5. Where an experienced developer would reach for something the learner hasn't met yet, use what they have and show the idiomatic form as an aside in the walkthrough.
- **Endless loops and waits.** The runner stops a stage's tests after 30 seconds with "The tests were stopped after 30 seconds. Something never finished: a loop with no way out, or code waiting for a message, a lock or a wake-up that never comes." For a test file it adds the tests that hadn't finished, as "These hadn't finished: answer_is_42."

## solution/

Only the files that differ from the starter, at the same relative paths. With the overlay applied, every stage's tests pass, `cargo clippy --all-targets -- -D warnings` is clean, and `cargo fmt --check` passes. Write the solution the way an experienced Rust developer would: idiomatic, no needless clones, doc comments on public items.

## history/

A challenge whose lesson is in the repository's past ships that past as patches, in `git format-patch` form. When the learner's workspace is created, and when it's reset, the app replays them into real commits, and verify builds the same repository for the starter and the solution. Without a `[[history]]` nothing changes: the workspace gets a new repository with one "Starter code" commit, as it always has.

```toml
[[history]]
branch = "main"
patches = "history/main"            # NNNN-*.patch files, git format-patch form, replayed in order
tags = { "v0.4.0" = 12 }            # tag name = number of the patch it points at

[[history]]
branch = "trim-padding"
from = { branch = "main", patch = 37 }   # forks from main after its patch 37
patches = "history/trim-padding"
checkout = true                     # the branch the learner starts on; exactly one
```

```
content/l11-maintainer/out-of-date/
  challenge.toml
  history/main/0001-Start-the-project.patch ... 0040-....patch
  history/trim-padding/0001-....patch ...
  starter/
  solution/
    history/trim-padding/0001-....patch ...   only with [[solution_history]]
```

- `patches` is a folder, relative to the challenge folder, under `history/`. It holds nothing but `NNNN-<subject>.patch` files numbered from 0001 with no gaps, as `git format-patch` names them, and those numbers are what `tags` and `from` count. A tag is a plain (lightweight) tag on the commit that patch made.
- The first entry starts the history and has no `from`. Every later entry forks from a branch listed before it, after one of that branch's patches; with no `patches`, it's just a branch pointing at that commit. Exactly one entry has `checkout = true`. Branch and tag names use letters, digits, `.`, `_`, `-` and `/`, starting with a letter or digit. An unknown key, a missing `checkout` or two of them, or a `from` or tag that names something that isn't there stops the challenge loading, with a message that says which.
- A challenge with a history needs git, 2.39 or later. Where git isn't installed, starting it fails with a message that says so, and no workspace is made.

### Making the patches

Make the history in a scratch repository outside this one, as the project's people would have made it, and commit each change with its author as the committer too, at the same date:

```sh
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
commit() {   # commit "Zoë Adeyemi" zoe@example.com 2026-03-04T16:30:00+01:00 "Trim the padding (#41)"
  GIT_AUTHOR_NAME="$1" GIT_AUTHOR_EMAIL="$2" GIT_AUTHOR_DATE="$3" \
  GIT_COMMITTER_NAME="$1" GIT_COMMITTER_EMAIL="$2" GIT_COMMITTER_DATE="$3" \
    git commit -q -m "$4"
}
```

Export each branch from where it starts: `main` from its root, a forked branch from its fork point.

```sh
git format-patch -q --zero-commit --no-signature --root main -o "$challenge/history/main"
git format-patch -q --zero-commit --no-signature "$(git merge-base main trim-padding)..trim-padding" -o "$challenge/history/trim-padding"
```

The replay gives each commit the patch's author, email and date, and makes the author its committer too, at the same date, with the user's and the system's git configuration, hooks and signing all ignored. So a history made as above replays to exactly the scratch repository's hashes, on every machine. Start the challenge with `rusty serve --content content --all-levels` and compare `git rev-parse main trim-padding` in the workspace with the scratch repository's. If they differ, one of these is why:

- A subject that starts with `Re:` loses it, and a commit message is cut at its first line that starts with `---`, where `git am` expects the diff to begin. Leading brackets other than `[PATCH ...]` are kept.
- An author with a long name gets a `From:` line folded over two lines, and git doesn't read those the same way every time (2.54 can take the email for the name). Verify fails a patch like that: give the author a shorter name.
- Merges and empty commits aren't exported by `git format-patch`, so each branch is a straight line of commits and the replayed history has no merge commits.
- Carriage returns survive (the replay passes `--keep-cr`), but a file with CRLF line endings is easy to break in an editor: keep them out unless they're the point.

The repository's `.gitattributes` marks `*.patch` as not text, so git never changes their line endings; don't let an editor strip their trailing spaces either, since a blank line of context in a patch is a single space.

### The workspace's repository

The rule, and why:

- **The tip of the `checkout` branch is the starter**: every file in `starter/` byte for byte, and nothing else, except the stage test files (each stage's `tests/<stage id>.rs` and the files its `test` checks name as targets), which are never in the history. The workspace's files are the tip's, so the learner starts with a clean working tree. They're copied from `starter/` as plain files, written new (so none is executable) with symbolic links skipped, so the tip can't have an executable file or a symlink either: verify's tip check refuses one, as a file that differs or one that's at the tip but not in the files. Files under `tests/` that aren't stage test files, such as `tests/common/mod.rs`, belong to the project and go in the history. So does a `.gitignore`: with a history the app writes none of its own.
- **The app makes no commit of its own.** `HEAD` is the checkout branch's tip, with no "Starter code" commit on top. An engine commit would be counted in `main..HEAD`, carried along by a rebase and would show in every `git log` the learner reads.
- **The stage test files are ignored, never committed.** The app lists all of them in the repository's `.git/info/exclude` when it makes the workspace, with `/target/` and `/Cargo.lock`, so they don't show in `git status` before or after their stage unlocks, and `git add -A` doesn't take them. Committing them as they arrive would put the app's commits in the learner's branch, at times the learner doesn't choose, perhaps in the middle of a rebase. Being ignored, they go with `git clean -fdx` (the `.git/info/exclude` that lists them stays), so before every check the runner puts back any test file of an unlocked stage that's missing, in any challenge; it never overwrites one the learner has edited, never makes a locked stage's, and never touches a test file the learner writes.
- **No commit in the history touches a stage test file**, or a test file the learner writes (a `target` only the solution has, a `regression` check's test). git treats an ignored file as expendable, so checking out a commit that has one, as `git bisect` and `git rebase` do, would overwrite the learner's copy and then delete it. Nor does any commit track a path with a component named `target`, `Cargo.lock`, `.git` or `.DS_Store`, at any depth and in any letter case (`crates/core/Target/x` and `docs/.ds_store` count): the app never copies those into a workspace, so the learner would start with them deleted. Verify fails a history that does either.
- A workspace that already has a repository keeps it: one made before histories existed, or one whose files the app rebuilds, isn't replayed over. Reset deletes the workspace, so it replays the history from the start.

What a test that runs `git` (with the rules in *An issue challenge*) can rely on, in the learner's workspace and in verify:

- `git status --porcelain` is empty in a new or reset workspace, before and after any stage unlocks, and shows exactly the learner's own changes and new files, never the stage test files, `target/` or `Cargo.lock`. A test asking for a clean tree passes once the learner has committed their work.
- `git log main..HEAD` (or `rev-list`) is the checkout branch's own commits plus the learner's, and no others. `git merge-base --is-ancestor main HEAD` and `git rev-list --merges` see only the history and the learner's commits, and the history has no merge commits.
- Commit hashes, authors, dates and subjects are the history's, the same everywhere. An `answer` still never takes a hash.

What it can't rely on: anything about the learner's own commits' author, committer or dates, which come from their git configuration (and in the image there may be none, so `git commit` asks who they are: a brief that has the learner commit says how to set `user.name` and `user.email`); a stage test file being in the history; or git in a `regression` check's test, whose baseline is a plain copy of the starter with no repository.

### The solution's repository

Verify lays the solution over the starter's workspace, made as the runner makes the learner's with every stage unlocked. Without a `[[solution_history]]` the solution's files are uncommitted changes on the starter's history, as a learner's are before they commit, so a test that wants them committed fails there. A challenge whose tests read the learner's history, such as one that asks for a rebase, ships the solution's history too:

```toml
[[solution_history]]
branch = "main"
patches = "history/main"            # the starter's own patches, reused

[[solution_history]]
branch = "trim-padding"
from = { branch = "main", patch = 40 }
patches = "solution/history/trim-padding"
checkout = true
```

It has the same form and rules, and its `patches` may be under `history/` or `solution/history/`. It replaces `[[history]]` for the solution: verify builds the solution's repository from it alone, then checks that its tip is the starter with the solution laid over it, stage test files aside, so a test asking for a clean tree passes. `solution/history/` is never copied into a workspace, shown as part of the solution, or given to the tutor. Export the solution's branches from a scratch repository in which you did what the learner will do, and give their commits authors and dates of their own, since a learner's would be theirs.

## Levels and the Library

- `content/levels.toml` lists the levels. A level is greyed out and its challenges can't be opened until it has `ready = true`; `rusty serve --all-levels` opens everything for authoring.
- `content/coverage/topics.toml` lists every topic. Each has an `id` (kebab-case, what challenges list in `topics`) and the `level` it belongs to. Give a topic a `title` and `links` (`{ title, url }` pairs to official docs or other free, stable pages) and they appear in the Library section of every challenge that lists the topic.
- `rusty verify` fails if a ready level has a topic with no challenge, no title or no links.

## What reviews keep finding

- Check every hint 3 against *Hints* above before anything else: a hint 3 that gives the answer is the most common finding of all.
- Show a skeleton of each construct the learner meets for the first time (the first `dyn Trait`, the first lifetime annotation), in the brief or the starter, because nobody can guess syntax they've never seen.
- Name the compiler errors the learner will meet in the brief, with the error code and the toolchain's exact wording, so they can match the screen to the brief; leave the fix to the learner.
- Add a `source` check only under the rule in *challenge.toml* above, since a check the brief doesn't state fails a learner for a choice they were never asked to make.
- Give a `write` challenge's core real code to write, not stubs that each take one line, because the core is where the level's idea gets practised.
- Write tests that a wrong but plausible solution fails (hashing a constant, a missed boundary), so passing the stage means the idea was understood.

## Verify

```
cargo run -- --content content verify --only l1-parking-meter
```

It checks: the id starts with `l<level>-`; metadata and files are complete (four stages, each with a brief, three hints and a walkthrough; an intro in `brief.md`; `starter/Cargo.toml` and `solution/`; at least one test for each stage with a `test` check); every prerequisite is a real challenge id; the starter's core stage does not pass, and fails in the way the kind says (a `fix-compile` starter must not compile; `write`, `fix-bug` and `issue` starters must, except that with `learner_adds` the core tests must fail to build for want of those crates and nothing else); every `source` check fails on the starter; every stage with a `miri` or `deny` check fails on the starter with those checks left out; every `miri` check with `starter_fails` finds undefined behaviour or a leak in the starter; every `deny` check fails on the starter; with the solution overlaid every stage's checks pass, including `regression`, `clippy`, `miri` and `deny` checks; no check has a key its kind doesn't take; the solution is clippy- and rustfmt-clean. It makes the starter's and the solution's copies as the runner makes a learner's workspace, git repository and all; for a challenge with a history it also checks that every patch applies, that no patch's `From:` line is folded, that the checkout branch's tip is the starter's files (and a `[[solution_history]]`'s tip the starter with the solution laid over it), and that no commit touches a stage's test file or a path with a component named `target`, `Cargo.lock`, `.git` or `.DS_Store` (at any depth, in any letter case). A challenge isn't done until this prints `ok`. Where Miri didn't run (the pinned nightly isn't installed, or Miri couldn't build its standard library), `ok` has a line under it saying how many `miri` checks were skipped, and the run ends with the commands for both; where cargo-deny isn't installed, the same for `deny` checks, with its install command.

Without `--only`, it also fails a challenge it couldn't load (a duplicate id, a `source` check with neither `needs` nor `forbids`, a `challenge.toml` that doesn't parse), a topic a challenge lists that isn't in `topics.toml`, and a ready level with gaps (see *Levels and the Library*). `--static` checks the structure only, without the cargo runs; `--strict` also fails on topics no challenge covers yet.

`scripts/verify-challenge.sh <dir>` is a quicker shell-only version of the cargo checks, for use before the engine is built. It doesn't replay histories, so a test that runs `git` fails there.
