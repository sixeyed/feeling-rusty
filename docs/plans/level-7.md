# Plan: Level 7, "Programs and crates"

Status: approved 2026-12-12.

## Goal

Level 7, "Working in the ecosystem", has one challenge (Inventory CLI) and 45 planned topics, 37 of them with no challenge. Levels 1 to 6 have six to eight challenges each; covering 45 topics would take about fourteen. So the level splits in two:

- **Level 7, "Programs and crates"**: writing a program that uses the standard library's I/O and other people's crates. This plan.
- **Level 8, "Crates for other people"**: API design, compatibility, testing, documentation, lints, workspaces and features. Its own plan, next.

This plan adds six challenges to Level 7 and keeps Inventory CLI as the capstone, reviewed for repetition once the others are written, as Log crunch was.

It keeps the shape of Levels 2 to 6: one core plus three stretches, 30 to 50 minutes. External crates are allowed from this level up.

## The levels after the split

| Level | Title | Directory | State |
|---|---|---|---|
| 7 | Programs and crates | `l7-ecosystem` | this plan |
| 8 | Crates for other people | `l8-libraries` | next plan; empty and greyed out until then |
| 9 | Advanced Rust | `l9-advanced` | was Level 8; one challenge, now `l9-polite-fetcher` |
| 10 | Maintainer track | `l10-maintainer` | was Level 9; one challenge, now `l10-issue-quoted-fields` |

Advanced Rust (40 topics, about half of them async) and the Maintainer track will be split later in the same way, which may end at twelve levels. Only unfinished, greyed-out levels are renumbered, so no learner's progress on a finished level moves.

## Which topics go where

**Stay in Level 7 (24):** `modules`, `paths`, `visibility-and-reexports`, `code-navigation-tools`, `files-and-io`, `stdin-and-args`, `environment-variables`, `std-tour`, `error-design`, `anyhow`, `thiserror`, `external-crates`, `chrono`, `rand`, `lazy-statics`, `rayon`, `benchmarking`, `logging-and-tracing`, `debugging-tools`, `serde`, `serde-json`, `cli-parsing`, `configuration`, `backward-compatibility`.

**Move to Level 8 (19):** `builder-pattern`, `api-design`, `must-use`, `non-exhaustive`, `sealed-traits`, `semver-and-msrv`, `test-driven-development`, `test-attributes-and-fixtures`, `mocking-with-traits`, `property-testing`, `snapshot-testing`, `rustdoc`, `doc-conventions`, `doc-tests`, `lints-table`, `clippy-lint-groups`, `editions`, `cargo-workspaces`, `feature-flags`.

**Move to the Maintainer track (2):** `cargo-deny` and `unsafe-in-dependencies`, which sit with its `dependency-audit` and `supply-chain-review` topics.

`doc-tests` is listed by Inventory CLI today. The capstone keeps its doc tests, but the topic is taught in Level 8, so it comes off the capstone's topic list.

## Not in this plan

- Level 8's challenges, and the later splits of Advanced Rust and the Maintainer track.
- Engine changes. Nothing here needs a new check kind.
- Tools the learner has to install. Every stage works with cargo, rustc, clippy and rustfmt. `criterion`, `cargo-deny` and debuggers are named in the walkthroughs and the reading links, never required.
- `clap`. The capstone parses its arguments by hand, which is the lesson there. See "Open questions".
- A release.

## The challenges

| Order | Id | Kind | Topics | Idea |
|---|---|---|---|---|
| 10 | `l7-print-shop` | refactor | modules, paths, visibility and re-exports, code navigation | A print shop's quoting code is one 400-line `lib.rs`. Split it into modules without changing what callers see. |
| 20 | `l7-tide-gauge` | write | files and I/O, stdin and args, environment variables, std tour | Summarise a file of tide readings: read lines, write a report, take input from a file or stdin, and settings from the environment. |
| 30 | `l7-bank-import` | refactor | error design, anyhow, thiserror | A statement importer reports every failure as a string. Give the library an error type callers can match, and the program errors with context. |
| 40 | `l7-rota` | write | external crates, chrono, rand, lazy statics | Build a staff rota: add crates to `Cargo.toml` yourself, work with dates, shuffle fairly with a seed. |
| 50 | `l7-photo-lab` | refactor | rayon, benchmarking | A photo lab processes a batch on a hand-built pool of threads, as in Level 6. Replace it with `par_iter`, then find out whether it was worth it. |
| 60 | `l7-parcel-sorter` | fix-bug | logging and tracing, debugging tools | Parcels go missing and the sorter says nothing. Add logging to see what it decides, fix what the log shows, and read a backtrace. |
| 70 | `l7-inventory-cli` | extend | modules, serde, serde_json, thiserror, CLI parsing, backward compatibility, configuration | The capstone: find your way round a multi-module crate and add to it the way its authors would. |

Prerequisites chain in order: each challenge lists the one before it, and Print shop lists `l6-log-crunch`.

### Stages

**Print shop** (refactor)
- core: `mod` and files: move the pricing code into `src/pricing.rs` behind `mod pricing;`. The tests call `print_shop::pricing::quote`.
- stretch1: paths: a module with children (`orders.rs` plus `orders/`), and `crate::`, `super::` and `use` to reach across them.
- stretch2: visibility: private by default, `pub(crate)` for helpers the crate shares but callers shouldn't see, and private fields with a constructor.
- stretch3: re-exports: `pub use` so callers write `print_shop::Quote` while the files stay nested. The public surface is a decision, separate from the file layout.

The brief points at `cargo doc --open` and go-to-definition as the way to see a crate's shape before moving anything.

**Tide gauge** (write)
- core: reading: `BufRead::lines` over anything that reads, so the function takes `impl BufRead` and the tests pass a `Cursor`. `io::Result` and `?`.
- stretch1: writing: a report to `impl Write`, with `writeln!`, and `BufWriter` and flushing for a real file.
- stretch2: arguments and stdin: `run(args, stdin, stdout)` with `-` meaning stdin. `std::env::args` and the real handles appear only in `main`.
- stretch3: the environment and paths: units from `GAUGE_UNITS` through a lookup the caller passes in, since the environment belongs to the whole process and tests share it; `Path` and `PathBuf` for the output file's name.

**Bank import** (refactor)
- core: an error enum with `thiserror`: one variant per way an import can fail, with `#[error("...")]` messages, so a caller can `match` on what went wrong.
- stretch1: causes: `#[from]` and `#[source]` wrap `io::Error` and `ParseIntError` without losing them, and the tests walk `source()`.
- stretch2: `anyhow` in the program: `anyhow::Result`, and `.context(...)` and `with_context` to say which file and which line. The tests read the whole chain.
- stretch3: where each belongs: `bail!` and `ensure!`, and downcasting in `main` to choose an exit code. An enum for a library, `anyhow` for a program.

**Rota** (write)
- core: adding a crate: the tests need `chrono`, and `Cargo.toml` doesn't have it. Add it, then build a week of shifts from a `NaiveDate`.
- stretch1: dates: adding days safely, weekdays and weekends, parsing and formatting `2026-12-14`.
- stretch2: `rand` with a seed: shuffle who gets which shift through `&mut impl Rng`, so the caller chooses the generator. The tests check the result is a fair permutation and that the same seed gives the same rota; they never assert an exact order, which may change between `rand` versions.
- stretch3: features and lazy statics: turn on a crate feature you need and leave the defaults you don't; then meet `lazy_static!` in older code and replace it with `LazyLock` from Level 6.

**Photo lab** (refactor)
- core: `par_iter().map().collect()` in place of the scoped-thread pool, with results in the same order.
- stretch1: adding up in parallel: `sum`, and `fold` with `reduce`. The combining step must give the same answer however the work is split. rayon's splits can't be forced, so the tests call the learner's `combine` function directly, grouping the same parts in different ways.
- stretch2: shared state: what rayon's closures refuse to capture and why (Level 6's `Send` and `Sync`), replacing a `Mutex<HashMap>` with a `fold` and `reduce`, and `par_sort`.
- stretch3: was it worth it: write a small timing harness with `Instant` and `black_box` that reports the median of several runs, and a size below which the code stays sequential. The walkthrough shows the same measurement in `criterion`.

**Parcel sorter** (fix-bug)
- core: the `log` crate: add `warn!` and `debug!` where the sorter makes a decision. The tests install a logger that keeps what it's given, and assert that a dropped parcel is reported. Then fix the bug the log shows.
- stretch1: levels: what is `info`, what is `debug`, what must never be logged (the customer's address), and not paying for a message nobody reads.
- stretch2: `tracing`: a span per parcel with fields, so the lines for one parcel can be told from another's.
- stretch3: a panic far from its cause: `RUST_BACKTRACE=1`, `dbg!`, and `#[track_caller]`. An `answer` check for the function where the bad value is created, and a test for the fix.

**Inventory CLI** (extend, exists)
- Reviewed after the six are written, for stages that repeat an earlier challenge. Its stages stay unless the review finds repetition.

## Tests that involve crates

- **No test depends on a crate's exact output across versions.** Starters ask for a major version (`chrono = "0.4"`), and the lock file is the learner's own, so tests assert properties, as Rota's shuffle does.
- **No network at test time.** Crates download when the learner first builds; the container image has them already.
- **Nothing is timed.** Photo lab's last stage tests that the harness reports a median and that the size rule is applied, never that parallel code is faster.
- **The environment is passed in.** No test sets a process environment variable.
- **Loggers are per test.** A test that reads log output installs its own collector through a helper in `tests/common/mod.rs`, so tests running side by side don't see each other's lines.
- Photo lab's tests follow Level 6's rules for threads.

## Checks beyond tests

Only where one construct is the stage's teaching point and tests can't pin it, each stated in the brief. As built:

| Challenge | Stage | Check | Rule | Message |
|---|---|---|---|---|
| Print shop | core | source | needs `mod pricing;` in `src/lib.rs` | Declare the pricing module, with its code in src/pricing.rs |
| Print shop | stretch1 | source | needs `mod line;` and `mod basket;` in `src/orders.rs` | Declare line and basket in src/orders.rs, each in a file of its own |
| Print shop | stretch2 | source | needs `pub(crate)` in `src/pricing.rs` | Share what the crate needs from pricing with pub(crate) |
| Print shop | stretch2 | source | forbids `pub product`, `pub copies` in `src/orders/line.rs` | Keep Job's fields private |
| Print shop | stretch3 | source | needs `pub use` in `src/lib.rs` | Re-export from src/lib.rs with pub use |
| Bank import | core | source | needs `#[error(` in `src/lib.rs` | Derive the error with thiserror |
| Rota | stretch3 | source | forbids `lazy_static` in `src/stretch3.rs` | Replace lazy_static! with LazyLock |
| Rota | stretch3 | source | needs `default-features` in `Cargo.toml`; forbids `default-features = true`, `default-features=true`, `default-features =true`, `default-features= true` | Keep chrono's default features turned off |
| Photo lab | core | source | needs `par_iter` in `src/lib.rs`; forbids `thread::scope`, `thread::spawn`, `Mutex` | Develop the batch with rayon's par_iter, not a pool of threads |
| Photo lab | stretch1 | source | needs `.sum`, `reduce` in `src/lib.rs` | Add up with rayon's sum and reduce |
| Photo lab | stretch2 | source | needs `fold`, `reduce` in `src/orders.rs`; forbids `Mutex`, `thread::scope`, `thread::spawn`, `.sort_by`, `.sort_by_key`, `.sort_by_cached_key`, `.sort_unstable_by`, `.sort_unstable_by_key` | Total the orders with fold and reduce, with no Mutex, and sort with rayon |
| Photo lab | stretch3 | source | needs `Instant`, `black_box` in `src/timing.rs` | Time each run with Instant, and keep the work with black_box |
| Photo lab | stretch3 | source | needs `sequential_or_parallel(` in `src/lib.rs` | Choose the path in develop_batch with sequential_or_parallel |
| Parcel sorter | stretch3 | answer | `ANSWER.txt` is `stop_for`, the function where the bad value is made | the runner's own ("Answer in ANSWER.txt") |
| Parcel sorter | stretch3 | source | needs `#[track_caller]` in `src/stretch3.rs` | Mark the function that panicked with #[track_caller] |
| Inventory CLI | stretch1 | unit | `cargo test --lib` passes | the runner's own ("Unit tests pass") |
| Inventory CLI | stretch1 | source | needs `serde_json::from_str` in `src/model.rs` | Test an old item with serde_json::from_str |
| Inventory CLI | stretch3 | doctest | `cargo test --doc` passes, with at least one doc test | the runner's own ("Doc tests pass") |
| Inventory CLI | stretch3 | fmt | `cargo fmt --check` is clean | the runner's own ("Formatted with rustfmt") |
| Inventory CLI | stretch3 | clippy | `cargo clippy --all-targets -- -D warnings` is clean | clippy's own |

Tide gauge has none. The design expected five checks (four `source` and one `answer`); there are twenty: fifteen `source` checks, the `answer` check, and Inventory CLI's `unit`, `doctest`, `fmt` and `clippy` checks. All five designed checks are there, Photo lab's core forbidding `Mutex` as well; the other fifteen are explained under "As built".

## Other work

- `content/levels.toml`: ten levels, with the titles and directories in the table above. Level 7's description is rewritten for its narrower scope.
- Rename the two later challenges and their directories, ids and crate names; move the topics as listed.
- A `title` and reading links for the 24 Level 7 topics. Level 8's topics get theirs with Level 8.
- `Dockerfile`: the image downloads the crates each *solution* uses, not only each starter's, since Rota's starter has no `chrono` or `rand` until the learner adds them.
- `docs/authoring.md`: the level directories, and the rules under "Tests that involve crates".
- `README.md`, `docs/design.md` and the home page: "nine levels" becomes ten, and the status line.
- `ready = true` for Level 7.

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all seven Level 7 challenges and no uncovered Level 7 topic.
- Level 7 opens in the app without `--all-levels`.
- The container image builds, and a Level 7 challenge's first check in it needs no network.

## Open questions

- **`clap`.** It is the crate most Rust command-line programs use, and this plan doesn't teach it. It could replace Tide gauge's hand-read arguments in stretch 2, at the cost of a slow first build and a stage about derive attributes more than about arguments. Proposed: leave it out, and name it in the capstone's walkthrough.
  - **Settled:** left out. Inventory CLI's stretch 3 walkthrough names it beside the hand-written `parse_invocation`, with a short `#[derive(Parser)]` example that isn't a dependency.
- **Lock files.** Starters carry no `Cargo.lock` today, by design: the workspace copy skips it. Pinning versions would make every learner's build identical, but needs an engine change and a way to keep the pins current. Proposed: stay unpinned, and write tests that don't care.
  - **Settled:** unpinned. The tests assert properties, and the briefs give a `0.x` crate's version in `cargo add`. With no lock file, the first build has to resolve versions, which is what the container finding under "As built" turns on.

## Other shapes considered

- **One Level 7 with fourteen challenges.** Rejected: twice the size of any other level.
- **Split by tool** (cargo and crates in one level, std in another). Rejected: a program uses both at once, and the split by who the code is for gives each level a capstone.
- **Keep the dependency audit in Level 7.** Rejected: it needs `cargo-deny`, and the Maintainer track already plans the same ground.

## As built

Where the level differs from the design above. One engine change was made after all, though "Not in this plan" ruled them out: the verify-only `learner_adds` rule below. It adds no check kind.

- **Tide gauge, not Weather station.** Level 1 already has Weather station (`l1-weather-station`), and the plan says no scenario reuses an existing challenge's, so the third challenge became Tide gauge (`l7-tide-gauge`), with its units from `GAUGE_UNITS`. The stages are as designed.
- **One engine change: `learner_adds`.** Rota's core is about adding a crate, so its starter has no `chrono`, and `rusty verify` rejected a `write` starter whose core tests don't build. `challenge.toml` gained an optional `learner_adds` list. With it, verify accepts a core build that fails only with unresolved imports or paths (E0432, E0433) that name a listed crate; it then copies the solution's `Cargo.toml` over the starter's and checks that the core tests build and fail, as any starter's must. A starter whose core builds despite the list fails verify. Only verify reads the key: the runner and the learner's page are unchanged, and the learner sees rustc's own error, whose help says to `cargo add` the crate. No check kind was added. Rota is the only challenge that uses it.
- **Print shop:**
  - The starter's `src/lib.rs` is 288 lines, not the 400 the design's table says.
  - Three `source` checks more than designed. Core needs `mod pricing;` and stretch 1 needs `mod line;` and `mod basket;` in `src/orders.rs`, because an inline `mod pricing { ... }` gives the same paths and passes every test, and the stage is about files. Stretch 2 forbids `pub product` and `pub copies` in `src/orders/line.rs`, because the tests can call `Job::new` and the getters but can't tell whether the fields stayed public.
  - The visibility rule in stretch 2's brief: everything that was public in the starter is the crate's API and stays public, `Basket`'s methods included; only what was made `pub` during core and stretch 1 so another module could use it becomes `pub(crate)`. The design's check, `pub(crate)` "in the module that holds the shared helper", is on `src/pricing.rs`, where `format_pence` lives.
- **Tide gauge:** stretch 3 also takes an optional second argument, a folder that already exists, and saves the report there, in a file named by `report_path`; `run_with` is `run` with the environment from a lookup, and `run` calls it with nothing set. Stretch 1's `write_report` flushes the writer itself, so a test can pin flushing.
- **Bank import:**
  - Core has a `source` check that `src/lib.rs` has `#[error(`, because thiserror's derive generates what a hand-written `Display` and `Error` would, so no test can tell them apart, and the derive is the stage's point.
  - Line numbers are fields of the error's variants (`WrongFields { line, found }`, `BadAmount { line, text, cause }`), and the program's context names only the file (`importing {path}`). `{:#}` still shows both.
  - The `anyhow` code is in the library's public `program` module (`run` and `exit_code`), so the tests can call it; `src/main.rs` only passes it the real arguments and output and turns the error into an exit code. Stretch 3's two rules are new behaviour: `bail!` for a missing argument and `ensure!` that every statement is for the same account.
- **Rota:**
  - Stretch 3's layout: `src/stretch3.rs` ships undeclared with two `lazy_static!` statics, and `lazy_static` is in no `Cargo.toml`, starter or solution. Declaring the module gives E0432 for `lazy_static` with rustc's `cargo add` help, and the brief says not to take it this time but to rewrite both statics with `LazyLock`. The new `closed_notice` needs chrono's `format`, so the feature to turn on is `alloc`. Reviewers found this more coherent than adding a crate only to remove it.
  - A second `source` check on stretch 3, on `Cargo.toml`: it needs `default-features` and forbids `default-features = true` in four spacings. A `source` check matches text, not TOML, so it is a nudge: it can't tell which dependency the key is on, and the brief says so.
  - The briefs give versions: `cargo add chrono@0.4 --no-default-features` and `cargo add rand@0.10`, because without one `cargo add` writes the newest release, and for a `0.x` crate the next minor release is a breaking one. Parcel sorter does the same with `cargo add tracing@0.1 --features log`. Photo lab's `cargo add rayon` needs none, since rayon is past 1.0.
- **Photo lab:** five `source` checks where the design had one. Core's forbids `Mutex` as well, because pushing prints into a locked `Vec` puts them in the order the threads finish, which the tests can only catch when there's more than one core. Stretch 1 needs `.sum` and `reduce` in `src/lib.rs`, so the loop doesn't stay. Stretch 2's needs `fold` and `reduce` in `src/orders.rs` and forbids `Mutex`, scoped or spawned threads and the standard library's sorts, because a scoped pool with the standard library's fold, reduce and sort passed every test. Stretch 3 needs `Instant` and `black_box` in `src/timing.rs`, and a call to `sequential_or_parallel(` in `src/lib.rs`, because the size rule is otherwise skippable: whether `develop_batch` goes through it can't be seen without watching threads. The starter has no `rayon`; the learner adds it in core.
- **Parcel sorter:**
  - Stretch 3 has a `source` check for `#[track_caller]` in `src/stretch3.rs` beside the designed `answer` check. The attribute only changes the location in a panic message, and testing that would need a panic hook, which is shared by every test in the process.
  - `tracing-core` 0.1 is a dev-dependency in the starter, for the test helper in `tests/spans/mod.rs` that collects spans one test at a time.
  - The learner adds `tracing` with its `log` feature, so that core's and stretch 1's tests, which read `log`, keep passing: while no `tracing` subscriber has been set, each event goes to `log` as well.
- **Inventory CLI:**
  - thiserror 2, as in Bank import, so the level uses one major version. Nothing else had to change for it.
  - Stretch 2 is raised: the message ends `none in stock` when nothing is left, otherwise `only 40 in stock`, which takes thiserror's extra format arguments. After Bank import the old stage was one familiar variant.
  - Stretch 1 asks the learner for a unit test in `src/model.rs` that reads an item written before reorder levels with `serde_json::from_str`, pinned by a `unit` check and a `source` check, because no other stage had the learner call `serde_json`.
  - Stretch 3 has `doctest`, `fmt` and `clippy` checks: `resolve_path`'s doc example must run, and the crate must match its authors' style. `doc-tests` stays a Level 8 topic; the brief shows a skeleton.
  - The store's unit tests write to a directory of each test's own and remove it.
- **Crate versions.** The manifests ask for `anyhow = "1"`, `thiserror = "2"`, `chrono = "0.4"` (default features off, `alloc` on), `rand = "0.10"`, `rayon = "1"`, `log = "0.4"`, `tracing = "0.1"` with `log`, `tracing-core = "0.1"`, `serde = "1"` with `derive`, and `serde_json = "1"`. On 2026-12-12 those resolved to anyhow 1.0.105, thiserror 2.0.21, chrono 0.4.46, rand 0.10.5, rayon 1.12.0, log 0.4.35, tracing 0.1.44, tracing-core 0.1.37, serde 1.0.230 and serde_json 1.0.157.
- **What the tests can't see.** Each was accepted in review as something no test or check can pin, and most are named in the brief or the walkthrough.
  - Print shop's stretch 3 tests pin the re-exported types as the same items, but a wrapper `fn` could stand in for `quote` or `parse_line`, and the check only asks for a `pub use` in `src/lib.rs`.
  - Tide gauge: nothing checks `main.rs`, which the learner tries by hand, and the tests can't tell whether the report file has a `BufWriter`. The brief's PowerShell notes weren't run.
  - Rota's `Cargo.toml` check passes on a TOML comment that says `default-features`, since `#` comments aren't removed, and can't tell `chrono`'s line from another crate's. No test can tell that a feature is off.
  - Photo lab's stretch 1 check can't tell rayon's `reduce` and `sum` from `Iterator`'s, so it catches a kept loop but doesn't pin parallelism. Its stretch 3 check passes on a call to `sequential_or_parallel` anywhere in `src/lib.rs`, and turns down a correct call written with a turbofish. The stable-sort tests fail an unstable sort today, but nothing guarantees they always will.
  - Parcel sorter's stretch 3 brief gives the shelf rule as a formula, so once the learner reads `stop_for` the bug shows; the `answer` check pins finding the function.
- **Progress.** Renumbering the later levels renamed `l8-polite-fetcher` to `l9-polite-fetcher` and `l9-issue-quoted-fields` to `l10-issue-quoted-fields`, so progress saved under the old ids doesn't carry over. Both levels were greyed out, so only authors who ran with `--all-levels` had any.
- **Offline in the container.** "Done when" asked for a first check in the image that needs no network, and that is true only on request. The image holds every starter's and solution's crates, plus `chrono` with its default features and `lazy_static`, the crates rustc's help suggests in Rota. But a learner's workspace has no `Cargo.lock`, so by default the first check of a challenge that uses crates asks the crates.io index which versions exist, and with no network it stops at "failed to get `chrono` as a dependency" and "Could not resolve host: index.crates.io". Started with `-e CARGO_NET_OFFLINE=true`, cargo resolves from the crates in the image, and with no network every Level 7, 9 and 10 solution passes, as do the briefs' `cargo add` commands. Offline isn't the default for two reasons. A workspace keeps the `Cargo.lock` its first build wrote, and a later image holds newer releases; offline cargo won't fetch a version the lock pins and the image lacks ("failed to download ... --offline was specified"), so every image after the first would break the workspaces built before it. And a learner who adds a crate the image doesn't hold would get a resolver error. The README says how to run offline, its two limits, and the cure for a stale lock file: delete it, or reset the challenge. Outside the container, a learner's first check of a Level 7 challenge downloads its crates.
