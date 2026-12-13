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
