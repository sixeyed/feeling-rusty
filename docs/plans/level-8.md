# Plan: Level 8, "Crates for other people"

Status: approved 2026-12-13, with every proposal under "Open questions" accepted as written.

## Goal

Level 8 is the second half of the old Level 7. Level 7 taught writing a program that uses other people's crates; Level 8 is the other side: writing a library that someone else depends on. It has 19 planned topics and no challenges.

This plan adds seven challenges, the last one the capstone. It keeps the shape of Levels 2 to 7: one core plus three stretches, 30 to 50 minutes, and every stage works with cargo, rustc, clippy and rustfmt alone.

## The challenges

| Order | Id | Kind | Topics | Idea |
|---|---|---|---|---|
| 10 | `l8-coffee-cart` | write | builder pattern, API design, `#[must_use]` | An ordering library for a coffee cart. Build an order with a builder, then make the API one a caller can't easily misuse. |
| 20 | `l8-loyalty-card` | write | test-driven development, test attributes and fixtures | A stamp card with rules for free drinks. You write the tests first, and the checks are on your tests as much as on your code. |
| 30 | `l8-energy-bill` | fix-bug | mocking with traits, property testing, snapshot testing | A billing library that reads the clock and a tariff service, so nobody could test it. Give it seams, then find the bugs the example tests missed. |
| 40 | `l8-recipe-scaler` | refactor | rustdoc, doc conventions, doc tests | A working library with no documentation and three examples that no longer compile. Document it the way the standard library is documented. |
| 50 | `l8-pet-hotel` | refactor | `[lints]` table, clippy lint groups, editions | A crate inherited from another team, with lint attributes scattered through it and still on the 2021 edition. Set the house rules in one place, then move to 2024. |
| 60 | `l8-route-planner` | refactor | cargo workspaces, feature flags | One crate that has grown a library and a program inside it. Split it into a workspace, then put serde support behind a feature. |
| 70 | `l8-shipping-rates` | extend | `#[non_exhaustive]`, sealed traits, semver and MSRV | The capstone: a library at 1.4.0 with users. Ship the next release without breaking any of them. |

Prerequisites chain in order: each challenge lists the one before it, and Coffee cart lists `l7-inventory-cli`.

### Stages

**Coffee cart** (write)
- core: a builder: `Order::builder().size(..).shots(..).build()`, where `build` returns a `Result` because some combinations aren't valid. Why a builder beats a constructor with six arguments.
- stretch1: arguments callers like: `impl Into<String>` and `impl IntoIterator`, and an enum in place of a `bool` (`Milk::Oat`, not `true`), so a call reads correctly at the call site.
- stretch2: `#[must_use]`: on the builder, on `build`, and on a function whose result is the whole point. A builder method called and dropped is a bug the compiler can report.
- stretch3: the traits callers expect: `Debug`, `Clone`, `PartialEq`, `Default`, `Display` and `FromStr`, and the naming conventions (`as_`, `to_`, `into_`; getters without `get_`) from the Rust API guidelines.

**Loyalty card** (write)
- core: red, then green: the brief gives the first rule in words. The learner writes `tests/stamps.rs` before the code; a `regression` check requires those tests to fail on the untouched starter and pass on their code, and our tests check the behaviour.
- stretch1: test attributes: `#[should_panic(expected = "...")]`, tests that return `Result` and use `?`, and `#[ignore = "why"]`.
- stretch2: fixtures: a helper that builds a card in a known state, shared by two test files through `tests/common/mod.rs`, and a temporary directory that removes itself with `Drop`.
- stretch3: unit or integration: a private function tested in a `#[cfg(test)]` module beside it, and what belongs in `tests/`. Running one test by name, and `-- --nocapture`.

**Energy bill** (fix-bug)
- core: a seam: the bill calls `SystemTime::now()` directly. Put the clock behind a trait and pass it in, so a test can fix the time; the first fixed-time test shows a bug at midnight.
- stretch1: fakes that record: a hand-written fake for the `Notifier` trait that keeps what it was sent, and when to take `impl Trait` and when `&dyn Trait`. The walkthrough shows the same fake in `mockall`.
- stretch2: property tests with `proptest`: the learner writes properties in `tests/props.rs` (a split bill adds up to the total; formatting then parsing gives the amount back). A `regression` check requires them to fail on the starter, which has a rounding bug no example test catches, and pass once it's fixed.
- stretch3: a snapshot test: the invoice's text is compared with a file. Change the layout as the brief asks, read the difference the failing test prints, and update the file on purpose. The walkthrough shows the same test in `insta`.

**Recipe scaler** (refactor)
- core: `///` on every public item and `//!` on the crate: a one-line summary, then detail, then `# Examples`. The crate warns on `missing_docs`, and a `clippy` check holds it to that.
- stretch1: doc tests: the three stale examples fail under `cargo test --doc`. Fix them, and use `?` with hidden `#` lines, `should_panic`, `no_run` and `compile_fail` where each fits.
- stretch2: the conventions: `# Errors` and `# Panics` sections (clippy's `missing_errors_doc` and `missing_panics_doc` are on), and links between items written as `` [`Recipe::scale`] ``.
- stretch3: the front page: crate-level docs with a quick start, and `#![doc = include_str!("../README.md")]` so the README's example is compiled and run as a doc test.

**Pet hotel** (refactor)
- core: the `[lints]` table: move the `#![warn(...)]` and `#![allow(...)]` attributes into `[lints.rust]` and `[lints.clippy]` in `Cargo.toml`. The four levels, and `unsafe_code = "forbid"`.
- stretch1: groups: turn on `clippy::pedantic` with a priority below the single lints that override it, fix what's worth fixing, and mark one deliberate exception with `#[expect(..., reason = "...")]`.
- stretch2: restriction lints: chosen one at a time (`unwrap_used`, `dbg_macro`, `print_stdout`), never the whole group, and the code changed to satisfy them.
- stretch3: editions: set `edition = "2024"` and fix what stops compiling: an identifier called `gen`, `unsafe extern`, and `std::env::set_var` now being unsafe. What `cargo fix --edition` does for you and what it leaves.

**Route planner** (refactor)
- core: a workspace: move the geometry code into a member crate, `crates/geo`, with a path dependency from the root package. The tests call `geo::distance`.
- stretch1: sharing between members: `[workspace.dependencies]`, `[workspace.package]` and `[workspace.lints]`, with `version.workspace = true` in each member. `cargo test -p geo` and `--workspace`.
- stretch2: an optional feature: serde support in `geo` behind `serde = ["dep:serde"]`, with `#[cfg_attr(feature = "serde", derive(...))]`. The stage's tests run twice: with the feature off and with it on.
- stretch3: features only add: the starter has a `no-rounding` feature that removes behaviour, which breaks whichever member didn't ask for it. Turn it into a feature that adds, and see why cargo's feature unification makes that the rule.

**Shipping rates** (extend, the capstone)
- core: room to grow: `#[non_exhaustive]` on the error enum and on the options struct, with a constructor in place of a struct literal. A `compile_fail` doc test shows what callers can no longer write.
- stretch1: a sealed trait: callers use `Carrier` but can't implement it, so a method can be added later. A private supertrait does it, and a `compile_fail` doc test proves it.
- stretch2: which version is it: `CHANGES.md` lists what went into this release. Decide the next version number (an `answer` check), and deprecate the old function with `#[deprecated(since, note)]` instead of removing it.
- stretch3: the oldest Rust you support: `rust-version` in `Cargo.toml` says 1.75, and a change used `LazyLock`, which is newer. Clippy's `incompatible_msrv` reports it; keep the promise by rewriting with `OnceLock`. Then finish as a release would: `clippy`, `fmt` and `doctest` checks.

## One engine change

Route planner's last two stages need tests run with a feature turned on, and a `test` check always runs `cargo test --test <stage id>` with the default features. No arrangement of `Cargo.toml` gets round that: a test target with `required-features` is refused, not built.

So the `test` check gains two optional keys:

```toml
checks = [
  { kind = "test" },                                           # as now: default features
  { kind = "test", target = "stretch2_serde", features = ["serde"] },
]
```

`target` names another file in `tests/`, and `features` is passed to cargo as `--features`. With neither key the check is what it is today, so no existing challenge changes. The runner shows the second check as its own row, titled with its features. `rusty verify` runs both against the solution.

Nothing else needs the engine. Workspaces work as they are, because the root stays a package with its own `tests/`. Learner-written tests use the `regression`, `unit` and `doctest` checks that exist.

## Tests in this level

Level 7's rules for crates still apply. Added here:

- **Property tests must be certain.** Where a `regression` check needs the learner's properties to fail on the starter, the starter's bug shows for a large share of inputs, so 256 random cases find it every time. Verify runs that check 50 times before the challenge is done.
- **A learner's tests are checked for red then green, not for quality.** A `regression` check proves the tests fail before the code is written and pass after. It can't tell a thorough test from a thin one; our own tests check the behaviour, and the brief says what the learner's tests are for.
- **What only another crate can see.** `#[non_exhaustive]` and a sealed trait change nothing inside the crate. Files in `tests/` are a separate crate, so they see the effect, but a test can't assert that code fails to compile. Those stages use a `compile_fail` doc test and a `source` check.
- **The MSRV isn't run.** Nothing installs Rust 1.75. Clippy's lint stands in for it, and the brief says so.
- **Snapshots are files in the challenge.** No test depends on a tool to accept a snapshot; the learner edits the file.

## Other work

- Titles and reading links for the 19 topics in `content/coverage/topics.toml`.
- `Dockerfile`: the image fetches the new crates (`proptest`, and `serde` for Route planner).
- `docs/authoring.md`: the two new keys on the `test` check, and the rules above.
- `README.md`, `docs/design.md` and the home page: the status line, and `ready = true` for Level 8.

## Not in this plan

- Tools the learner has to install: `cargo-semver-checks`, `cargo-insta`, `cargo-msrv` and `cargo-hack` are named in walkthroughs and reading links, never required.
- `mockall` and `insta` as dependencies. See "Open questions".
- Publishing to crates.io. The capstone stops at a release that's ready to publish.
- The later splits of Advanced Rust and the Maintainer track.
- A release.

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all seven Level 8 challenges and no uncovered Level 8 topic.
- Level 8 opens in the app without `--all-levels`.
- The container image builds with the new crates in it.

## Open questions

- **`insta` or a snapshot file by hand.** `insta` is what most projects use, but accepting a snapshot needs `cargo-insta` or an environment variable, and the page's runner can set neither. Proposed: a hand-written comparison with a file, and `insta` in the walkthrough.
- **`mockall` or hand-written fakes.** Proposed: hand-written. A fake is ten lines, it teaches what a mock is, and `mockall`'s macros are a slow first build for one stage.
- **`proptest` as a dependency.** Proposed: yes. Property testing can't be taught without a generator and shrinking, and writing those by hand is a different lesson. It adds to the first build of Energy bill only.
- **Workspaces and features in one challenge.** They could be two, making eight challenges. Proposed: one, since the feature stages need the workspace to show unification.
- **Teaching in the capstone.** Shipping rates introduces three topics as well as reusing the level. Inventory CLI did the same in Level 7. The alternative is a seventh teaching challenge and an eighth that only revisits.

## Other shapes considered

- **Testing as one challenge.** Rejected: five topics, and writing tests first is a different habit from choosing a testing technique.
- **Lints with documentation.** Rejected: both are "finish the crate" work, but together they make seven stages' worth. Editions sits with lints because both are settings in `Cargo.toml` that change what the compiler accepts.
- **Compatibility first.** Rejected as the opening challenge: `#[non_exhaustive]` and sealing only make sense once the learner has designed an API and has callers, so it closes the level.

## Checks as built

Every check beyond a stage's own `tests/<stage id>.rs`, as built. The design named the `regression` checks in Loyalty card and Energy bill, Recipe scaler's `clippy` check, Route planner's two feature rows, and in Shipping rates an `answer` check, `source` checks beside the `compile_fail` doc tests, and `clippy`, `fmt` and `doctest` to finish; the rest are explained under "As built".

| Challenge | Stage | Check | Rule | Message |
|---|---|---|---|---|
| Coffee cart | stretch2 | clippy | `cargo clippy --all-targets -- -D warnings` is clean, so the two `#[expect(unused_must_use)]` lines in `tests/stretch2.rs` fail it until `#[must_use]` is on the builder and on `larger` | the runner's own ("Clippy is clean") |
| Loyalty card | core | regression | the learner's `tests/stamps.rs` fails on the starter and passes on their code | the runner's own (two rows) |
| Loyalty card | stretch1 | test | `target = "card_text"`: the learner's `tests/card_text.rs` runs at least one test, and passes | the runner's own ("Tests in tests/card_text.rs") |
| Loyalty card | stretch1 | source | needs `should_panic` in `tests/card_text.rs`; forbids `#[should_panic]` | Check a panic's message with #[should_panic(expected = ...)] |
| Loyalty card | stretch1 | source | needs `Result<()`, `?` in `tests/card_text.rs` | Write a test that returns a Result and uses ? |
| Loyalty card | stretch1 | source | needs `#[ignore` in `tests/card_text.rs`; forbids `#[ignore]` | Ignore a test with #[ignore = ...], giving the reason |
| Loyalty card | stretch2 | test | `target = "card_text"` and `target = "saved_cards"`, two rows | the runner's own ("Tests in tests/card_text.rs", "Tests in tests/saved_cards.rs") |
| Loyalty card | stretch2 | source | needs `mod common` in `tests/card_text.rs` | Use the shared helpers in tests/card_text.rs |
| Loyalty card | stretch2 | source | needs `mod common` in `tests/saved_cards.rs` | Use the shared helpers in tests/saved_cards.rs |
| Loyalty card | stretch3 | unit | `cargo test --lib` passes | the runner's own ("Unit tests pass") |
| Loyalty card | stretch3 | source | needs `fn free_drinks_in` in `src/lib.rs`; forbids `pub fn free_drinks_in` | Keep free_drinks_in private |
| Energy bill | stretch2 | regression | the learner's `tests/props.rs` fails on the starter and passes on the fixed code | the runner's own (two rows) |
| Energy bill | stretch2 | source | needs `instalments(`, `format_pounds(`, `parse_pounds(` in `tests/props.rs` | Write a property for instalments and one for formatting then parsing |
| Planting plan | core | clippy | clean, with `missing_docs` warned | the runner's own ("Clippy is clean") |
| Planting plan | stretch1 | doctest | `cargo test --doc` passes | the runner's own ("Doc tests pass") |
| Planting plan | stretch2 | doctest, clippy | as above, with `missing_errors_doc` and `missing_panics_doc` on | the runner's own |
| Planting plan | stretch3 | doctest | as above | the runner's own ("Doc tests pass") |
| Planting plan | stretch3 | source | needs `include_str!` in `src/lib.rs` | Make the README the crate's front page with include_str! |
| Pet hotel | every stage | clippy | clean, under the crate's own `[lints]` table | the runner's own ("Clippy is clean") |
| Pet hotel | core | source | needs `[lints`, `unsafe_code`, `deny`, `missing_docs`, `missing_errors_doc`, `missing_panics_doc`, `manual_range_contains` in `Cargo.toml` | Set every lint level from src/lib.rs in a [lints] table in Cargo.toml |
| Pet hotel | core | source | forbids `#![deny(`, `#![warn(`, `#![allow(`, `#![forbid(`, `manual_range_contains` in `src/lib.rs` | Take the crate-wide lint attributes out of src/lib.rs |
| Pet hotel | stretch1 | source | needs `pedantic`, `priority` in `Cargo.toml`; forbids `doc_markdown`, `cast_lossless`, `uninlined_format_args`, `struct_excessive_bools` | Turn on clippy's pedantic group, with a priority below the single lints |
| Pet hotel | stretch1 | source | needs `expect(`, `reason`, `struct_excessive_bools` in `src/lib.rs`; forbids `allow(`, `doc_markdown`, `cast_lossless`, `uninlined_format_args` | Mark each exception with #[expect] and a reason, not #[allow] |
| Pet hotel | stretch2 | source | needs `unwrap_used`, `dbg_macro`, `print_stdout` in `Cargo.toml` | Turn on unwrap_used, dbg_macro and print_stdout |
| Pet hotel | stretch2 | source | forbids `.unwrap()`, `.expect(`, `dbg!`, `println!`, `print!`, `eprintln!`, `eprint!`, `unwrap_used`, `dbg_macro`, `print_stdout` in `src/lib.rs` | Change the library's code rather than mark what the lints find |
| Pet hotel | stretch3 | source | needs `2024` in `Cargo.toml` | Move the crate to the 2024 edition |
| Pet hotel | stretch3 | source | needs `unsafe extern` in `src/lib.rs`; forbids `allow(` | Keep calling C, from an unsafe extern block |
| Route planner | stretch2 | test | `target = "stretch2_serde"`, `features = ["serde"]` | the runner's own ("Tests with the serde feature") |
| Route planner | stretch3 | test | `target = "stretch3_eta"`, `features = ["eta"]` | the runner's own ("Tests with the eta feature") |
| Shipping rates | core | doctest | `cargo test --doc` passes, the `compile_fail` example included | the runner's own ("Doc tests pass") |
| Shipping rates | stretch1 | doctest | as above | the runner's own ("Doc tests pass") |
| Shipping rates | stretch2 | answer | `RELEASE.txt` is `2.0.0` | the runner's own ("Answer in RELEASE.txt") |
| Shipping rates | stretch3 | source | forbids `LazyLock` in `src/rates.rs` | Read the rate cards without LazyLock, which needs Rust 1.80 |
| Shipping rates | stretch3 | doctest, fmt, clippy | `cargo test --doc`, `cargo fmt --check` and clippy pass | the runner's own |

A stage not in the table runs its own test file and nothing else. Shipping rates has no `source` check on `#[non_exhaustive]`, `#[deprecated(` or the sealed trait: its tests pin each instead (see "As built").

## As built

Where the level differs from the design above. The one engine change became three, each needed by a stage.

- **Planting plan, not Recipe scaler.** Level 3's Kitchen scales is already a bakery's recipe scaler, so the fourth challenge was re-themed as a garden centre's planting plan, `l8-planting-plan` in `content/l8-libraries/planting-plan/` (09998ab). Its links are written as `` [`Plan::scale`] ``. The stages are as designed.
- **The engine changes.**
  - The designed one: a `test` check takes `target` and `features`, each such check is its own row in the runner, titled with its features, and verify runs it against the solution (0f2f3fa, 4cbb681). A test file that needs a feature starts with `#![cfg(feature = "...")]`, so it still builds for clippy with the default features.
  - A `target` can be a test file the learner writes, present in the solution only (f6c672d, ca94a85), so Loyalty card's `card_text` and `saved_cards` are built and run. With it, a `test` check whose run succeeds but runs no test fails, for every `test` check; a run that crashes keeps its output; and a `regression` baseline counts as failed only when a test failed there, or the run was stopped for taking too long, when every test is listed as not run. That last is a change for existing challenges too: a learner's regression test that crashes the original code without a failed test (an abort, a stack overflow) used to count as failing there, and no longer does.
  - The page's editor has a **New file** action, with a create-only route, `POST /challenges/{id}/file` (12d7382, 1f2cff4, 248da22). The page could edit files but not create them, and Loyalty card, Energy bill and Route planner ask for new files, as do earlier `regression` stages. With it, every file route refuses `.git`, `target`, `Cargo.lock` and `.DS_Store` in any letter case, and a path with a control character in it.
- **Coffee cart:** `#[must_use]` on the builder and on `larger` is pinned by the `#[expect(unused_must_use)]` lines in `tests/stretch2.rs` under the `clippy` check. On `build` it can't be pinned, since a `Result` is already `#[must_use]`, so it's taught, not required. There's no `source` check. The brief says Pet hotel is where the learner writes `#[expect]` themselves, and it is: Pet hotel's stretch 1.
- **Loyalty card:** the learner's test files run through `test` checks with `target` (`card_text`, `saved_cards`). Stretch 1's attributes are pinned by `source` checks on the learner's test file, not by a `regression` check, because the untouched starter lacks the functions those tests call.
- **Energy bill:**
  - The clock seam is already cut in the starter, since a `fix-bug` starter must compile and the core tests pass a clock of their own; the learner threads it through and finds the midnight bug.
  - The tariff is passed in. There is no tariff service, though the design's table has one.
  - Stretch 2's `source` check needs calls to `instalments(`, `format_pounds(` and `parse_pounds(` in `tests/props.rs`, so both properties are written. proptest's failure persistence is off in the file the starter gives, so no `tests/props.proptest-regressions` is left behind.
- **Planting plan:** a `source` check removes comments, doc comments included, so what the docs say is pinned by stage tests that read `src/` and `README.md` as text, and by the doc tests. Links are checked as written, not as resolving; `cargo doc` reports the ones that don't. Two dodges in those tests were closed in review (6dac5b2, 79d53f5).
- **Pet hotel:**
  - `unsafe_code` is `deny`, not `forbid`: the crate calls `abs` from the C library, and `forbid` allows no exception, so it can't sit beside any `unsafe`. `forbid` is taught through the error it causes.
  - `examples/front_desk.rs` holds the `std::env::set_var` call that stretch 3's edition change makes unsafe, and the `println!` calls that stretch 2's `print_stdout` finds in it.
  - Every stage has a `clippy` check and two `source` checks, where the design named none (81206fc). Stretch 1's check on `src/lib.rs` also forbids `doc_markdown`, `cast_lossless` and `uninlined_format_args`, because one crate-level `#![expect(...)]` naming all four lints passed without fixing the first three.
- **Route planner:**
  - An `eta/` crate, the dispatch team's, ships in the starter for the feature-unification stage. The removing feature is `no-rounding`, and the learner replaces it with `precise`, which adds `exact_distance`.
  - The manifests are read as text by a small TOML reader in `tests/common/mod.rs`, so `version.workspace = true` and its other spellings all count. Optional serde is pinned by a manifest test (b689460), and whether a type is serialisable in a build is read by a probe in `tests/probe/mod.rs` that compiles either way. The `stretch3_eta` row checks that `minutes` uses the exact distance, but not that the exact distance comes from geo: an empty `precise`, with eta working the distance out itself, passes, so `exact_distance` in geo is taught, not checked.
- **Shipping rates:**
  - The answer is `2.0.0`, in `RELEASE.txt`.
  - The design's `source` checks for `#[non_exhaustive]` and `#[deprecated(` were replaced by pins in the tests: `tests/core.rs` denies `unreachable_patterns`, so its `match` with a `_` arm only builds once `QuoteError` is `#[non_exhaustive]`; `tests/stretch2.rs` denies `unfulfilled_lint_expectations` and calls `quote_pence` under `#[expect(deprecated)]`, so it only builds once the function is deprecated; and helpers in `tests/source/mod.rs` read `src/` for what no build shows, such as `#[non_exhaustive]` on `QuoteOptions`, how `Carrier` is sealed and the `compile_fail` examples.
  - The shops that depend on the crate are a callers' suite in `tests/callers/mod.rs`, which runs inside every stage's tests, so a change that breaks a caller fails every stage.
  - Stretch 3's test also refuses a moved `rust-version` and any setting that quietens `incompatible_msrv`, in `src/`, `Cargo.toml` or a `clippy.toml` (41880f5).
- **Crate versions.** The manifests ask for `proptest = "1"` (default features off, `std` on), `serde = "1"` with `derive`, and `serde_json = "1"`. On 2026-12-13 those resolved to proptest 1.12.0, serde 1.0.230 and serde_json 1.0.157.
- **The open questions** were settled as proposed: hand-written fakes and a hand-written snapshot comparison, with `mockall` and `insta` shown in Energy bill's walkthrough; `proptest` as a dev-dependency of Energy bill; workspaces and features in one challenge; and a capstone that teaches three topics.
- **What the tests can't see.** Each is named in the brief or the walkthrough.
  - Coffee cart: `#[must_use]` on `build`, above.
  - Loyalty card and Energy bill: a `regression` check proves red then green, not that the learner's tests are thorough.
  - Pet hotel's `Cargo.toml` checks read text, so they can't tell which level goes with which lint, or `pedantic = "allow"` from `"warn"`, and `reason` is looked for once in `src/lib.rs`, not once per attribute. Nothing reads the example, so an `#[allow]` there slips past.
  - Planting plan's links are checked as written, not as resolving.
  - Pet hotel's edition is pinned only by the text `2024` in `Cargo.toml`: `edition = "2021" # 2024 later` passes every check, since `unsafe extern`, `r#gen` and an `unsafe` block round `set_var` are all valid on 2021.
  - Route planner: that `precise` carries `exact_distance`, above.
  - Shipping rates: the MSRV isn't run. Clippy's `incompatible_msrv` stands in for Rust 1.75, and it knows about the standard library, not the language.
- **The container.** The image needed no change for Level 8. Its pre-fetch runs `cargo fetch` for each starter and again with the solution overlaid, and `cargo fetch` takes every workspace member's dependencies, optional ones included, so Route planner's `crates/geo` and its optional serde are covered; Energy bill's `proptest` comes from its starter. The Dockerfile's comment now says so. With `CARGO_NET_OFFLINE=true` and no network, Energy bill's and Route planner's solutions build and pass their tests in the image, Route planner's with `--features serde` and `--features eta` too.
