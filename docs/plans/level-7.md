# Plan: Level 7, "Programs and crates"

Status: proposed 2026-12-12, waiting for approval.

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
| 20 | `l7-weather-station` | write | files and I/O, stdin and args, environment variables, std tour | Summarise a file of readings: read lines, write a report, take input from a file or stdin, and settings from the environment. |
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

**Weather station** (write)
- core: reading: `BufRead::lines` over anything that reads, so the function takes `impl BufRead` and the tests pass a `Cursor`. `io::Result` and `?`.
- stretch1: writing: a report to `impl Write`, with `writeln!`, and `BufWriter` and flushing for a real file.
- stretch2: arguments and stdin: `run(args, stdin, stdout)` with `-` meaning stdin. `std::env::args` and the real handles appear only in `main`.
- stretch3: the environment and paths: units from `STATION_UNITS` through a lookup the caller passes in, since the environment belongs to the whole process and tests share it; `Path` and `PathBuf` for the output file's name.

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

Only where one construct is the stage's teaching point and tests can't pin it, each stated in the brief. Expected:

| Challenge | Stage | Check | Rule |
|---|---|---|---|
| Print shop | stretch2 | source | needs `pub(crate)` in the module that holds the shared helper |
| Print shop | stretch3 | source | needs `pub use` in `src/lib.rs` |
| Rota | stretch3 | source | forbids `lazy_static` in `src/stretch3.rs` |
| Photo lab | core | source | needs `par_iter`, forbids `thread::scope` and `thread::spawn` |
| Parcel sorter | stretch3 | answer | the name of the function where the bad value is created |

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

- **`clap`.** It is the crate most Rust command-line programs use, and this plan doesn't teach it. It could replace Weather station's hand-read arguments in stretch 2, at the cost of a slow first build and a stage about derive attributes more than about arguments. Proposed: leave it out, and name it in the capstone's walkthrough.
- **Lock files.** Starters carry no `Cargo.lock` today, by design: the workspace copy skips it. Pinning versions would make every learner's build identical, but needs an engine change and a way to keep the pins current. Proposed: stay unpinned, and write tests that don't care.

## Other shapes considered

- **One Level 7 with fourteen challenges.** Rejected: twice the size of any other level.
- **Split by tool** (cargo and crates in one level, std in another). Rejected: a program uses both at once, and the split by who the code is for gives each level a capstone.
- **Keep the dependency audit in Level 7.** Rejected: it needs `cargo-deny`, and the Maintainer track already plans the same ground.
