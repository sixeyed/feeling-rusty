# Plan: Level 10, "Advanced Rust"

Status: approved 2026-12-23, with every proposal under "Open questions" accepted as written.

## Goal

Level 10 has 19 planned topics and no challenges. This plan adds eight, in the shape of Levels 2 to 9: one core plus three stretches, 30 to 50 minutes each.

The level covers what a working Rust developer meets less often but has to be able to read and, now and then, write: the sharper corners of the type system, macros of both kinds, conditional compilation, and `unsafe` with the tools that keep it honest.

It is the first level where the stable toolchain is not enough for every topic. Miri and `cargo fuzz` need nightly, and a profiler is a separate program. How far the level goes to meet them is the main decision in this plan (see "Open questions").

## The challenges

| Order | Id | Kind | Topics | Idea |
|---|---|---|---|---|
| 10 | `l10-seating-plan` | write | const generics, const fn, higher-ranked trait bounds | A theatre's seating grid whose size is part of its type. Sizes worked out at compile time, and a function that takes any row-picker closure. |
| 20 | `l10-smoke-alarm` | extend | attributes, cfg, panic hooks and backtraces | A sensor library with optional features, and a crash report it writes when something panics. |
| 30 | `l10-recipe-card` | write | declarative macros, reading macros | Write `macro_rules!` macros for a recipe book, then read ones you didn't write and say what they expand to. |
| 40 | `l10-name-badge` | write | procedural macros | A derive macro in a crate of its own: `#[derive(Badge)]` writes the code that prints a conference badge for any struct. |
| 50 | `l10-coat-check` | write | unsafe basics, raw pointers, safety docs and invariants | A fixed-size ring of pegs built on raw pointers, behind a safe interface, with every `unsafe` block justified in writing. |
| 60 | `l10-leaky-tap` | fix-bug | undefined behaviour, `MaybeUninit`, `static mut`, Miri | Code that passes its tests and is still wrong. Find the undefined behaviour and remove it. |
| 70 | `l10-phrase-book` | extend | FFI strings | Pass strings to C and take them back: `CString`, `CStr`, who owns what, and Rust functions C can call. |
| 80 | `l10-parcel-scanner` | fix-bug | fuzzing, profiling | The capstone: a label parser that falls over on input nobody thought of and is slower than it should be. Find both with tools, not by reading. |

Prerequisites chain in order; Seating plan lists `l9-status-page`.

### Stages

**Seating plan** (write)
- core: `struct Plan<const ROWS: usize, const SEATS: usize>` over `[[Seat; SEATS]; ROWS]`. Two plans of different sizes are different types, and the compiler rejects mixing them.
- stretch1: `const fn`: capacity and price bands worked out at compile time, used in a `const` and in an array length. What a `const fn` may and may not do.
- stretch2: generic code over any `N`: `impl<const N: usize>` for a row, a default for a const parameter, and a compile-time check with `const { assert!(..) }`.
- stretch3: higher-ranked trait bounds: a method taking `F: for<'a> Fn(&'a Row) -> &'a Seat`. The stage starts from the error you get without `for<'a>`.

**Smoke alarm** (extend)
- core: attributes that change what the compiler tells you: `#[must_use]`, `#[deprecated]`, `#[non_exhaustive]`, `#[allow]` and `#[expect]` with a reason. Checked with clippy as well as tests.
- stretch1: `#[cfg(feature = "...")]`: an optional `celsius` feature adds an API. The stage's tests run with the feature on and with it off.
- stretch2: `cfg!`, `#[cfg_attr]`, `#[cfg(test)]` and `#[cfg(debug_assertions)]`, and why code behind a `cfg` that is off is never even type-checked.
- stretch3: `std::panic::set_hook`, `PanicHookInfo`, `Location` and `Backtrace::capture`: write a one-line crash report, then restore the previous hook.

**Recipe card** (write)
- core: a first `macro_rules!`: one pattern, fragment specifiers (`expr`, `ident`, `ty`), and why it is a macro and not a function.
- stretch1: repetition: `$( ... ),*` with a trailing comma, building a `Vec` of ingredients.
- stretch2: several arms, a macro calling itself, hygiene (a local in the macro can't clash with the caller's), and `$crate` so the macro works from another crate.
- stretch3: reading: three macros to read, each with a question about what a call expands to. Checked with `answer` checks, and the brief shows how to see an expansion for yourself.

**Name badge** (write; starter has a `badge-derive` member crate)
- core: a derive macro with `syn` and `quote`: parse a struct, emit an `impl Badge` naming the type.
- stretch1: walk the fields: the badge lists each field's name and value.
- stretch2: a helper attribute, `#[badge(skip)]` and `#[badge(label = "...")]`.
- stretch3: errors a user can act on: deriving on an enum reports a `compile_error!` at the right span, tested with a doc test marked `compile_fail`.

**Coat check** (write)
- core: what `unsafe` allows and what it doesn't: the five things, an `unsafe` block around one raw pointer read, and a `// SAFETY:` comment. The crate denies `clippy::undocumented_unsafe_blocks`.
- stretch1: raw pointers: `*const T` and `*mut T`, `add`, `read` and `write`, and a ring buffer over a boxed slice that never hands out a pointer.
- stretch2: an `unsafe fn` with a `# Safety` section saying what the caller must promise, and a safe wrapper that keeps the promise. Clippy's `missing_safety_doc` is denied.
- stretch3: the invariant: write down what must always be true of the struct, and fix the one safe method in the starter that can break it.

**Leaky tap** (fix-bug)
- core: undefined behaviour is not a crash: a function that reads out of bounds and passes its test anyway. What the compiler is allowed to assume.
- stretch1: `MaybeUninit`: an array filled one slot at a time, where the starter calls `assume_init` too early.
- stretch2: `static mut`: a counter that is a data race. Replace it with an atomic or a `OnceLock`, and see why the 2024 edition rejects references to a `static mut`.
- stretch3: Miri: see "Open questions". The stage is two bugs no ordinary test catches.

**Pocket translator** (extend)
- core: `CString::new` and why it can fail; `as_ptr` and the dangling pointer you get from a temporary.
- stretch1: `CStr::from_ptr`, `to_str` and `to_string_lossy`: taking a string from C that may not be UTF-8. The tests call C library functions that are already linked, such as `strlen`, so no C compiler is needed.
- stretch2: `extern "C" fn` with `#[unsafe(no_mangle)]`: Rust functions C could call, which must not panic across the boundary and must check for null.
- stretch3: ownership across the boundary: `CString::into_raw` and `from_raw`, and a `free` function to match every function that hands a string out.

**Parcel scanner** (fix-bug, capstone)
- core: a fuzz target: a function from bytes to nothing that must never panic. The test drives it with a small seeded generator and finds the panic in the starter's parser.
- stretch1: from a crash to a fix: shrink the failing input by hand, add it as a regression test, fix the parser. A `regression` check.
- stretch2: measuring: a counting allocator shows the parser allocates once per field. The test sets a budget and the starter is over it.
- stretch3: a second property, round trip: parse, print, parse again. It finds a bug no crash would.

## Engine and image

- **Member crates** already work (Level 8), and the image already fetches every member's dependencies, so Name badge needs no engine change. `syn`, `quote` and `proc-macro2` join the offline cache.
- **`features` on a test check** already exists. Smoke alarm needs one stage tested twice, with a feature on and off; if one stage can't carry two test checks with different features, that is a small engine change, to confirm in the first task.
- **Miri**: see below.

## Open questions

- **Miri.** It needs a nightly toolchain. Three ways:
  1. *Run it for real.* A new `miri` check kind, a pinned nightly with the Miri component in the image, and a learner running locally installs the same nightly. The check is skipped with instructions when the nightly isn't there, and the stage's ordinary tests still decide a pass. Costs: an engine change, a larger image (to be measured), and a second toolchain to keep pinned.
  2. *Show it.* No engine change. The brief shows Miri's report for each bug and how to run it yourself. Each bug also has a test that catches it by other means.
  3. *Leave Miri to Level 11.*

  Proposed: option 1. Running Miri is the lesson, and a level about `unsafe` that never runs it is teaching half of it. Option 2 is the fallback if the image grows too much.
- **Fuzzing without `cargo fuzz`.** It needs nightly and a C++ toolchain. Proposed: the fuzz target is an ordinary function driven by a seeded generator in a stable test, and the walkthrough shows the same function under `cargo fuzz`. The skill taught is writing targets and properties, which carries over unchanged.
- **Profiling without a profiler.** A sampling profiler can't run inside the checks. Proposed: measure allocations with a counting allocator, which is deterministic, and have the walkthrough cover `samply` and flame graphs for time.
- **FFI without a C compiler.** Proposed: call C library functions that are already linked and test the exported Rust functions from Rust. Building C with the `cc` crate would need a compiler in the image and on every learner's machine.
- **Eight challenges for 19 topics.** Procedural macros and FFI strings get a challenge each because each needs four stages. Seating plan carries three unrelated type-system topics; the alternative is nine challenges.
- **Order.** Type system and macros first, `unsafe` in the second half, tools last. The other defensible order puts `unsafe` first while the learner is fresh.

## Not in this plan

- `unsafe` beyond one struct: writing allocators, collections with their own layout, `Pin` projection, atomics and lock-free code.
- Attribute and function-like procedural macros, beyond a mention in the walkthrough.
- Sanitizers, `loom`, and benchmarking with `criterion`.
- Level 11.

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all eight challenges and no uncovered Level 10 topic.
- Level 10 opens in the app without `--all-levels`.
- The image builds, and every Level 10 solution passes in it with no network.

## Checks as built

Every stage's checks, as committed in its `challenge.toml`. A stage with no `checks` array runs its own `tests/<stage id>.rs` and nothing else; that is written "test" below. A `test` or `miri` check with a `target` runs that file in place of the stage's own, and the file arrives in the workspace with its stage.

| Challenge | Stage | Checks |
|---|---|---|
| Seating plan | core, stretch1, stretch2, stretch3 | test |
| Smoke alarm | core | test; clippy |
| Smoke alarm | stretch1 | test; test (`stretch1_celsius`, features `celsius`); clippy |
| Smoke alarm | stretch2 | test; test (`stretch2_celsius`, features `celsius`); unit; source; clippy |
| Smoke alarm | stretch3 | test; source; clippy |
| Recipe card | core, stretch1 | test |
| Recipe card | stretch2 | test; source; unit; doctest |
| Recipe card | stretch3 | answer `HALF_BATCH.txt` = `200`; answer `COUNT_STEPS.txt` = `6`; answer `SEASON.txt` = `52` |
| Name badge | core, stretch1, stretch2 | test |
| Name badge | stretch3 | test; doctest |
| Coat check | core | test; test (`core_freed`); source; clippy; miri |
| Coat check | stretch1 | test; test (`stretch1_freed`); source; clippy; miri |
| Coat check | stretch2, stretch3 | test; clippy; miri |
| Leaky tap | core | test; miri (`starter_fails`); source |
| Leaky tap | stretch1 | test; miri (`starter_fails`); clippy; source |
| Leaky tap | stretch2 | test; miri (`stretch2_miri`, `starter_fails`); source |
| Leaky tap | stretch3 | test; miri (`starter_fails`); source |
| Pocket translator | core | test; source; clippy; miri |
| Pocket translator | stretch1 | test; clippy; miri |
| Pocket translator | stretch2 | test; test (`stretch2_errors`); test (`stretch2_nulls`); clippy; miri; miri (`stretch2_errors`); miri (`stretch2_nulls`) |
| Pocket translator | stretch3 | test; clippy; miri (`stretch3_ownership`) |
| Parcel scanner | core | test |
| Parcel scanner | stretch1 | regression (`regression`, a file the learner writes); test |
| Parcel scanner | stretch2, stretch3 | test |

Every `clippy` check is `cargo clippy --all-targets -- -D warnings` with the default features. Coat check, Leaky tap and Pocket translator deny `clippy::undocumented_unsafe_blocks` and `clippy::missing_safety_doc` at the top of `src/lib.rs`, and Coat check denies `unsafe_op_in_unsafe_fn` as well, so an `unsafe fn`'s body needs its own blocks in the 2021 edition too.

The `source` checks. Strings count, comments don't.

| Challenge | Stage | File | Needs | Forbids | Message |
|---|---|---|---|---|---|
| Smoke alarm | stretch2 | `src/reading.rs` | `cfg_attr`, `not(feature` | | Make the dead_code expectation on celsius_tenths depend on the feature with cfg_attr |
| Smoke alarm | stretch3 | `src/crash.rs` | `Backtrace::capture` | | Take the backtrace with Backtrace::capture |
| Recipe card | stretch2 | `src/lib.rs` | `mod from_inside` | `extern crate self` | Declare the from_inside module in src/lib.rs |
| Coat check | core | `src/lib.rs` | `unsafe` | | Reach the coat through the peg's raw pointer, in an unsafe block |
| Coat check | stretch1 | `src/lib.rs` | `add(`, `read(`, `write(` | | Reach each peg with add, and move coats on and off with read and write |
| Leaky tap | core | `src/day.rs` | | `unsafe` | Read the day's hours with no unsafe in src/day.rs |
| Leaky tap | stretch1 | `src/fill.rs` | `MaybeUninit::` | `uninit().assume_init()`, `uninit() .assume_init()`, `zeroed().assume_init()`, `zeroed() .assume_init()`, `mem::zeroed` | Use MaybeUninit, with no uninit().assume_init(), zeroed().assume_init() or mem::zeroed |
| Leaky tap | stretch2 | `src/usage.rs` | | `static mut`, `unsafe` | Keep the total and the tariff with no static mut and no unsafe |
| Leaky tap | stretch3 | `src/history.rs` | | `unsafe` | Fix the history in safe code, with no unsafe left in src/history.rs |
| Pocket translator | core | `src/ffi.rs` | `strlen` | | Ask C's strlen for the length, through a pointer from a CString |

Some lessons are pinned by a test that reads `src/` as text, rather than a `source` check: Seating plan's stretch 2 looks for a `const { assert!(` block, Smoke alarm's core fails on any `allow(` under `src/` or in `Cargo.toml`, or a `clippy.toml` or `.cargo/config.toml`, and Name badge's stretch 3 looks for a `compile_fail` block that derives `Badge` on an enum.

## As built

Where the level differs from the design above, and why.

- **The `miri` check.** The open question on Miri was settled as option 1: run it for real. So the engine has a new check kind, `{ kind = "miri" }`, with the optional `target` and `features` keys that `test` has. It runs `cargo +<nightly> miri test --test <target>` through the same code as a `test` check (process group, stop, output limits), under a limit of 300 seconds rather than 30, since Miri runs code many times more slowly: one allocation-heavy probe took 201 seconds. Like `clippy`, it runs only once the checks before it pass. When Miri finds undefined behaviour the check fails and the learner sees Miri's report; the test that was running fails and the ones after it are not run. Miri also isolates the program: a test that reads a file or asks for the wall-clock time stops with "unsupported operation", so no file a `miri` check runs does either.
- **The pinned nightly.** The nightly is pinned by date in one file at the root of the repo, `miri-toolchain`, which says `nightly-2026-12-23`. The engine reads it when it is built, and the Dockerfile, CI and `scripts/check.sh` read the same line. It was the newest nightly with Miri for macOS on Apple silicon and for Linux on both architectures. The engine runs it with `RUSTUP_AUTO_INSTALL=0`, so a missing toolchain is reported, not downloaded, and with `MIRIFLAGS` removed, as `RUSTFLAGS` already was.
- **Skipped.** Where the nightly, its `miri` component or `rust-src` isn't installed, or Miri can't build its own standard library (a first run with no network), the check's result is a new status, `skipped`, with the command that fixes it: `rustup toolchain install nightly-2026-12-23 --profile minimal --component miri,rust-src`, or `cargo +nightly-2026-12-23 miri setup` run once online. A skipped check never fails a stage and never passes one: the stage's other checks decide. A stage's own status is never `skipped`. The web page shows a skipped check in amber, apart from passed and failed. `rusty verify` says how many `miri` checks it skipped. The cost was accepted when it was decided: a learner without the nightly passes the Miri stages on their ordinary pins alone, and after installing Miri may see a stage they had finished fail.
- **The verify rules that keep Miri from deciding a pass.**
  - A stage needs at least one check that isn't `miri`.
  - The starter must fail the core stage, and every later stage that has a `miri` check, with its `miri` checks left out. Otherwise a stage that only Miri fails on the starter could be passed unchanged wherever Miri is missing.
  - A `miri` check can say `starter_fails = true`, a key the design didn't have. Verify then runs it alone on the starter, with every stage's test files, and requires Miri's own finding ("Undefined Behavior", "memory leaked" or "a thread deadlocked"), not a failed assertion, an abort or the time limit, which an ordinary run sees too. Leaky tap uses it on all four stages.
  - A stage with `starter_fails` also needs an ordinary check that the starter fails outright: a failing test, lint or `source` check, not a build error and not a check waiting on one. Starter tests that don't build say nothing about a bug only Miri sees, and once a learner made them build, they could pass without Miri with the bug still there.
  - Not enforced: a stage whose bug only Miri finds, written without `starter_fails`, isn't protected by the last two rules. `docs/authoring.md` tells authors to use it.
- **The image.** It installs the pinned nightly with the `miri` and `rust-src` components and builds Miri's standard library at build time into `/usr/local/lib/miri-sysroot`, named by `MIRI_SYSROOT`, readable by any user. `rust-src` is removed after that, since nothing needs it once the sysroot exists. The first attempt built the sysroot in the runtime user's cache, and every run in the container tried to rebuild it and failed: Miri decides whether a sysroot is current from the times and sizes of its source files, and the image layer kept the times only to the second. With `MIRI_SYSROOT` set, a run never builds or checks a sysroot, so it needs no network, no home directory and no particular user.
- **A test program that dies.** Level 10 is the first level where a learner's mistake commonly aborts the test binary (a panic out of an `extern "C"` function, a failed check in the standard library, a segfault), so the engine now reports it. When the binary ends without libtest's own summary line, the stage fails with "The test run stopped before it finished: the test program crashed or was aborted, so some tests have no result.", then "These hadn't finished: ..." naming the tests with no result, which show as not run. Tests that had finished keep their results. Then comes what the program printed after the last result, which holds the learner's own panic message and its file and line, then stderr. A run counts as finished only when libtest's summary is there and its counts match the number of tests the run started with, so a test that calls `std::process::exit(0)` is a crash too; before, it passed the stage.
- **Editions.** Leaky tap and Pocket translator use the 2024 edition, because what it changed is part of their lessons: references to a `static mut` are rejected, `extern` blocks are `unsafe extern`, and `no_mangle` is written `#[unsafe(no_mangle)]`. Both briefs say so. The other six use 2021, like the rest of the course.
- **syn 2.** Name badge asks for `syn = { version = "2", features = ["derive"] }`, `quote = "1"` and `proc-macro2 = "1"`. syn 3 came out before the build; the challenge stays on 2, as the design says, because far more documentation and examples are written for it. The build resolved syn 2.0.119, quote 1.0.47 and proc-macro2 1.0.107. The three crates are also dev-dependencies of the root crate, a departure from "the member crate only": stretch 3's tests compile the learner's `badge-derive/src/expand.rs` again as a module, so they can check each error's message and where its span starts, which a `compile_fail` doc test can't see. So `expand.rs` may use only syn, quote, proc-macro2 and std, and the brief says so.
- **Seating plan:** the higher-ranked bound is `F: for<'a> Fn(&'a [Seat; SEATS]) -> &'a Seat`, not the design's `&'a Row`, since `SeatRow` is stretch 2's trait and a row is an array. Stretch 2's `const { assert!(..) }` is pinned by a test that reads `src/` as text.
- **Smoke alarm:**
  - Each feature stage has two test files, one built with `celsius` and one without; one stage can carry two `test` checks with different features, which needed no engine change.
  - Core's `#[expect]` lesson is guarded by a test that fails on any `allow(` in `src/`, an allow in `Cargo.toml`'s lint tables, or a `clippy.toml` or `.cargo/config.toml`, since each would silence the lints without the attribute.
  - Stretch 2's `cfg_attr` is a `source` check because the `clippy` check can't turn features on.
  - Stretch 3's tests each hold a lock for the whole test and restore the previous panic hook before asserting, and they run the learner's code under `catch_unwind`, so a `todo!()` fails its rows rather than aborting the test binary.
- **Recipe card:** stretch 2's `$crate` is pinned by two tests inside the crate, in `src/from_inside.rs`, which the starter ships but doesn't declare; a crate that names itself in its macros fails them. A `source` check requires the `mod from_inside` line and forbids `extern crate self`, which would let the hard-coded name resolve. The crate docs hold a doc test that must compile beside the `compile_fail` one.
- **Name badge:** the starter's derive writes an impl with an empty title and a `todo!()` body, so the core tests build and fail when they run.
- **Coat check:**
  - No stage uses `starter_fails`. The starter's bodies are `todo!()` and the broken method in stretch 3 is wrong in a defined way, so the ordinary tests fail it.
  - A `Drop` that never frees passes every functional test and clippy, so core and stretch 1 each have a second test file, `core_freed` and `stretch1_freed`, with a counting allocator that checks live bytes come back to zero. Those files are left out under Miri (`#![cfg(not(miri))]`).
  - Every coat in the tests is a `&'static str`, an `i32` or a small type that counts its drops, so the natural wrong answers (a double drop, a coat left behind) fail an assertion in defined code rather than after undefined behaviour.
- **Leaky tap:**
  - Every module is declared in the starter, so every stage's Miri target builds against the starter and `starter_fails` sees real undefined behaviour, not a build error. Three of the four `source` checks forbid `unsafe` in the stage's file: once the bug is gone, nothing defined can show that the undefined behaviour has gone with it.
  - The stretch 2 tests start their threads together at a `Barrier`, so the lost update in the starter fails every run (100 of 100 on macOS and Linux, debug and release) and Miri finds the data race on every seed tried (64 of 64).
  - The starter's `static mut` code was rewritten so it doesn't trip `clippy::deref_addrof`: it had failed a correct stretch 1 answer's `clippy` check while stretch 2 was still at its starter code, which verify couldn't see, as it overlays the whole solution.
- **Pocket translator's title.** The challenge was designed as "Phrase book" and retitled because Level 5 already has a challenge of that name; its id, `l10-phrase-book`, its folder and its crate were kept.
- **Pocket translator:** stretch 2's tests are in three files, `stretch2`, `stretch2_errors` and `stretch2_nulls`, each with a `test` and a `miri` check, so a careless export that aborts on a bad input leaves the other files' rows standing. Stretch 3's Miri target, `stretch3_ownership`, has no counting allocator: with one, Miri counts every allocation as C heap and can't report a `CString` freed with C's `free`. The tests call only `strlen`, `malloc` and `free`, which Miri can run; most other C string functions stop it with "unsupported operation".
- **Parcel scanner:** a core test checks that the fuzz target lets a panic in the parser through, so a target that catches it can't pass once the parser is fixed. Stretch 1's tests don't name the bug or the input that finds it. Stretch 2's budget is one allocation per label: the natural fix makes none, and a design that gathers a label's fields into one `Vec` makes one, which is still the lesson.
- **Limits, declared in the briefs.**
  - Leaky tap stretch 1: an `assume_init` that is still too early, written so the `source` check doesn't see it (split across statements, or called as `MaybeUninit::assume_init(x)`), passes every check but Miri. Nothing defined can tell.
  - Leaky tap: a `source` check reads one file, so moving the `unsafe` into `src/lib.rs` or a new module passes core, stretch 2 and stretch 3 without Miri. With Miri, its checks still find the undefined behaviour there.
  - Pocket translator: a double free, or freeing with the wrong allocator, is caught only by Miri. The counting tests catch a leak.
  - Parcel scanner: shrinking the crash by hand is taught, not checked. Any input that crashes the starter's parser makes a valid regression test.
  - Coat check: whether the `// SAFETY:` comments and the `# Invariants` section are true. Clippy only checks that they are there.
- **Parked engine notes.** Found during the build and left for later, since they affect every level: a `source` check also matches text inside string literals; a regression test that fails after the fix shows its row with no output; and a learner who prints a summary line with the right counts can hide a crash, though the stage still fails.
- **Image size.** Before Level 10 the image was 2,101,638,125 bytes (`docker image inspect`'s `Size`). With the nightly and Miri's sysroot it was 2,940,585,461 bytes at the last build during the level's engine work, and 2,941,405,185 bytes as built for this level's opening, 0.84 GB more than before. The nightly's minimal profile is about 500 MB and Miri's standard library about 90 MB, in one layer.
- **The container.** With `--network none` and `CARGO_NET_OFFLINE=true`, as the image's own user, `rusty verify` passed every challenge with no `miri` check skipped: 72 challenges in 266 seconds on an Apple silicon Mac. Run under a user id with no account in the image, seven of the eight Level 10 challenges passed again, Miri included, since Miri's standard library is in a place any user can read. Name badge didn't: the image's crate cache is in its own user's home, which no other user can read, so offline cargo finds no `proc-macro2`. That holds for every challenge that uses crates, in Level 7 on, and isn't new; the Helm chart runs as the image's user. Name badge's syn, quote and proc-macro2 come from the image's cache, and its first build finishes in seconds, far inside the build limit. The image's pre-fetch needed no change: it fetches every starter's dependencies and every solution's, dev-dependencies included.
