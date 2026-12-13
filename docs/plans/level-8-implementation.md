# Level 8 Implementation Plan

**Goal:** Build Level 8, "Crates for other people": one small engine change, seven challenges ending in the Shipping rates capstone, then mark the level ready.

**Architecture:** Content, plus two optional keys on the engine's `test` check. Each challenge is a folder under `content/l8-libraries/`, proved by `rusty verify`. The engine gains no new check kind.

**Tech Stack:** Rust (std, and the crates `proptest`, `serde`, `serde_json`), TOML and Markdown for content; the `test`, `clippy`, `fmt`, `doctest`, `unit`, `regression`, `answer` and `source` checks.

**Spec:** `docs/plans/level-8.md`. Read it first: it has each challenge's theme, kind, topics and four stages, the engine change, and the rules for tests in this level. Its "Open questions" are settled as proposed: a hand-written snapshot comparison, hand-written fakes, `proptest` as a dependency, workspaces and features in one challenge, and a capstone that teaches. Also read `docs/authoring.md`, which every challenge must follow.

## Global Constraints

- External crates are allowed, and only these: `proptest` in Energy bill, `serde` and `serde_json` in Route planner. Ask for a major version (`proptest = "1"`), never an exact pin. `mockall` and `insta` are named in walkthroughs as text, never depended on.
- No tool the learner must install: every stage works with cargo, rustc, clippy and rustfmt. `cargo-semver-checks`, `cargo-insta`, `cargo-msrv` and `cargo-hack` appear only in walkthroughs and reading links.
- Package name = challenge id; `edition = "2021"`, except where Pet hotel's stretch3 moves to 2024; a library crate.
- One core plus three stretches; core 10–20 minutes, 30–50 minutes in all.
- 3–7 tests per stage, descriptive names.
- Level 7's rules in `docs/authoring.md`, "Tests that involve crates", apply: deterministic, no network, nothing timed, no process environment variable or working directory changed by a test, files written under a directory of the test's own in `std::env::temp_dir()` and removed.
- A property test the learner must write fails on the starter for a large share of inputs, so proptest's default 256 cases find the bug every time. The `regression` check that depends on it is run 50 times against the starter and 50 times against the solution before the challenge is done.
- A snapshot is a file in the challenge that the learner edits. No test needs a tool or an environment variable to accept one.
- Nothing installs Rust 1.75. Clippy's `incompatible_msrv` stands in for it, and the brief says so.
- A stage's tests finish in a few seconds once the crates are built.
- Exactly three hints per stage, graded, to the standard in `docs/authoring.md`. Hint 3 doesn't list every step or state the conclusion.
- Walkthrough 150–350 words per stage plus code. Its claims about Rust, cargo, clippy, rustdoc and each crate are exact, and checked against the current documentation, not from memory.
- The learner has done Levels 1 to 7 and the Level 8 challenges before this one. Anything else a stage needs, the brief introduces. No async, no `unsafe` of the learner's own (Pet hotel's stretch3 has the learner mark existing code `unsafe`, which the brief explains), no macros of the learner's own.
- The brief names every function, type, trait and signature the tests use, shows a skeleton for each first-of-its-kind construct on something that isn't the exercise, and names every compiler error, lint message and panic message the learner is bound to meet, as rustc and clippy 1.100 print it.
- Tests use only forms the learner has met by that stage. Test helpers that do more are described in the brief in a sentence.
- A `source` check goes only where one construct is the stage's teaching point and no test, lint or doc test can pin it; the stage's brief states it; it accepts every reasonable spelling. One added or dropped during the build is reported.
- A stage's lesson can't be skipped: each is pinned by types in the tests' signatures, by a test, by a lint check, by a doc test, or by a `source` check.
- A write challenge's core has the learner write real code.
- Everything is original; no scenario reuses an existing challenge's. No emojis. Plain, friendly, direct prose, British spelling.
- `starter/` is rustfmt-clean except deliberately broken code; the solution is clippy- and rustfmt-clean.
- `order` and `prerequisites` as the spec says.
- Leave no `Cargo.lock`, `target/` or `proptest-regressions/` under `content/`.
- Work on the branch `features/level-8`. Commit by path only; never push.

## Review Focus

- **A learner's test that is flaky by design.** A property test whose bug shows for a small share of inputs passes on the starter some of the time, and the `regression` check then fails a correct learner. Count the share of inputs that show the bug, and run the check 50 times.
- **Files a test tool leaves behind.** proptest writes `proptest-regressions/` beside a failing test, and a stale one replays an old failure. The starter's proptest configuration turns persistence off, and the brief says why.
- **A check that passes with the lesson skipped.** `#[allow(missing_docs)]` to quiet the docs lint, an `#[allow]` where `#[expect]` with a reason is the lesson, a `pub` trait that isn't sealed but passes the tests, `#[non_exhaustive]` left off because tests inside the workspace can't tell. Each is pinned, and the pin is reported.
- **Features and the workspace under the engine.** The engine copies the starter into a workspace folder, overlays the solution in verify, and runs cargo from the root with a shared target directory. A member crate under `crates/`, a `--features` check and a `regression` check each still work there, on a cold build and a warm one.
- **Claims about tooling.** What `[lints]` priorities do, which lints are in which clippy group, what `cargo fix --edition` changes and leaves, what the 2024 edition rejects, which release stabilised `LazyLock`, `OnceLock` and `#[expect]`, what counts as a breaking change under cargo's semver rules. Each checked against the Cargo Book, the Edition Guide, the clippy lint list and the API Guidelines.

---

### Task 1: The `test` check's `target` and `features` keys

**Files:** Modify `crates/feeling-rusty/src/content.rs`, `checks.rs`, `verify.rs`; `docs/authoring.md`; `docs/api.md` and `web/src` only if the check's row needs a new field to show its title.

**Interfaces:** Produces the `challenge.toml` form `{ kind = "test", target = "stretch2_serde", features = ["serde"] }`. `target` is optional and defaults to the stage id; `features` is optional and defaults to none.

- [ ] Unit tests first: a check with neither key parses to what it is today; `target` names the test file; `features` is passed as `--features a,b` to both the `--no-run` build and the run; an empty `features` list is the same as none.
- [ ] Implement in the runner and in verify. Verify requires `tests/<target>.rs` to exist in the starter, fails a `target` or `features` key on any other check kind, and runs every `test` check of a stage against the solution.
- [ ] The runner's row for a check with features is titled with them (for example "Tests with the serde feature"); a stage with two `test` checks shows two rows. Rebuild `web/dist` on Node 26 only if `web/src` changed.
- [ ] `docs/authoring.md`: the two keys, in the checks list and one sentence after it.
- [ ] `cargo test` passes; `cargo run -- --content content verify` prints `ok` for every existing challenge; `scripts/check.sh` passes.
- [ ] Commit: "Let a test check name its target and turn on features"

### Task 2: The topics and the guide

**Files:** Modify `content/coverage/topics.toml`, `docs/authoring.md`.

- [ ] Give each of the 19 Level 8 topics a `title` and two or three `links`, in the style of Levels 1 to 7: The Rust Book, the Cargo Book, the rustdoc book, the Edition Guide or the API Guidelines first where they have a section, then std docs, the clippy lint list, a crate's docs on docs.rs, Rust by Example. Each link teaches that topic at a section anchor where one exists; no two topics that one challenge lists share a link.
- [ ] Check every link: HTTP 200, and any `#anchor` exists in the page.
- [ ] `docs/authoring.md`: the `content/l8-libraries/` directory, and a short section, "Tests in a library challenge", with the five rules from the spec's "Tests in this level" and the proptest persistence rule from this plan. Keep the guide's voice; about 10 to 15 lines.
- [ ] `cargo run -- --content content verify` still prints `ok` for every challenge.
- [ ] Commit: "Give the Level 8 topics titles and reading links"

### Tasks 3 to 9: the challenges

One task per challenge, in order. The spec's table and stage lists say what to build.

| Task | Directory | Id | Kind | `topics` |
|---|---|---|---|---|
| 3 | `content/l8-libraries/coffee-cart/` | `l8-coffee-cart` | write | `builder-pattern`, `api-design`, `must-use` |
| 4 | `content/l8-libraries/loyalty-card/` | `l8-loyalty-card` | write | `test-driven-development`, `test-attributes-and-fixtures` |
| 5 | `content/l8-libraries/energy-bill/` | `l8-energy-bill` | fix-bug | `mocking-with-traits`, `property-testing`, `snapshot-testing` |
| 6 | `content/l8-libraries/recipe-scaler/` | `l8-recipe-scaler` | refactor | `rustdoc`, `doc-conventions`, `doc-tests` |
| 7 | `content/l8-libraries/pet-hotel/` | `l8-pet-hotel` | refactor | `lints-table`, `clippy-lint-groups`, `editions` |
| 8 | `content/l8-libraries/route-planner/` | `l8-route-planner` | refactor | `cargo-workspaces`, `feature-flags` |
| 9 | `content/l8-libraries/shipping-rates/` | `l8-shipping-rates` | extend | `non-exhaustive`, `sealed-traits`, `semver-and-msrv` |

**Files (each task):** create `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`, `starter/` (`Cargo.toml`, `src/`, `tests/core.rs`, `tests/stretch1.rs`, `tests/stretch2.rs`, `tests/stretch3.rs`) and `solution/`.

**Steps (each task):**

- [ ] Write the solution and the four test files first.
- [ ] Derive the starter from the solution for the kind, as `docs/authoring.md` says.
- [ ] Write `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`.
- [ ] `cargo run -- --content content verify --only <id>` prints `ok`.
- [ ] Run the starter's failing tests 20 times and the solution's tests 20 times; record the results and the solution's cold build time.
- [ ] Run the task's other Review Focus checks and record them, with the pin for each stage's lesson.
- [ ] Check every hint against the standard in `docs/authoring.md`.
- [ ] Commit: "Add the <title> challenge"

**Per-challenge decisions:**

- **Task 3, Coffee cart:** prerequisites `["l7-inventory-cli"]`. Std only. core's tests fix the builder's shape by calling it. stretch2 has `checks = [test, clippy]`: the starter for that stage has a call site in the library that drops a builder or a result, so `unused_must_use` fires once the attribute is on and `-D warnings` holds the learner to fixing the call; a `source` check needs `#[must_use` in the builder's file. stretch3's tests use the traits (`assert_eq!`, `{:?}`, `.clone()`, `Default::default()`, `to_string()`, `parse()`), and its naming is pinned by the method names the tests call.
- **Task 4, Loyalty card:** prerequisites `["l8-coffee-cart"]`. Std only. core has `checks = [regression (test = "stamps"), test]`; the starter compiles with the rule's function returning a wrong, plain value so the learner's tests can fail on it by assertion, not by a build error. stretch1 has a `regression` or `source` check on the learner's test file for each attribute, whichever pins it without failing a reasonable spelling. stretch2's fixture is used by two of the learner's test files through `tests/common/mod.rs`. stretch3 has `checks = [test, unit]`.
- **Task 5, Energy bill:** prerequisites `["l8-loyalty-card"]`. `proptest = "1"` as a dev-dependency in the starter from the start. core's tests pass a fixed clock, so the trait's signature is the pin. stretch1's tests take the learner's fake through the `Notifier` trait. stretch2 has `checks = [regression (test = "props"), test]`, and the starter's `tests/props.rs` holds the proptest configuration with failure persistence off and one worked property on something that isn't the exercise. stretch3's snapshot is `tests/snapshots/invoice.txt`; the comparison helper prints a line-by-line difference and is in the starter.
- **Task 6, Recipe scaler:** prerequisites `["l8-energy-bill"]`. Std only. core has `checks = [test, clippy]` with `#![warn(missing_docs)]` in the starter's `lib.rs`, and a `source` check forbids `allow(missing_docs` there. stretch1 has `checks = [test, doctest]`. stretch2 turns on `clippy::missing_errors_doc` and `clippy::missing_panics_doc` in the starter and has `checks = [test, doctest, clippy]`; intra-doc links are pinned by `#![deny(rustdoc::broken_intra_doc_links)]` only if a check the engine has runs rustdoc's lints, otherwise by a `source` check, and the report says which. stretch3 has `checks = [test, doctest, source needs "include_str!" in src/lib.rs]`, and the README is in the starter.
- **Task 7, Pet hotel:** prerequisites `["l8-recipe-scaler"]`. Std only. The behaviour tests pass on the starter and at every stage. core has `checks = [test, clippy, source on Cargo.toml needs "[lints", source on src/lib.rs forbids "#![warn(" and "#![allow("]`. stretch1 has `checks = [test, clippy, source needs "expect(" and "reason"]`, with `pedantic` and its `priority` pinned by a `source` check on `Cargo.toml`. stretch2's lints are pinned the same way, and clippy does the rest. stretch3 has `checks = [test, source on Cargo.toml needs "2024"]`; the starter's code compiles on 2021 and fails on 2024 for exactly the three reasons the spec names, and the walkthrough shows what `cargo fix --edition` would have done.
- **Task 8, Route planner:** prerequisites `["l8-pet-hotel"]`. `serde` (with `derive`) and `serde_json`, optional in the solution's `geo`. The root stays a package with its own `tests/`; the starter has no `crates/`. The solution overlays `Cargo.toml`, `src/` and `crates/geo/`. If verify or the runner can't handle a member crate the learner creates, stop and report it with the failing output. stretch2 has `checks = [test, { kind = "test", target = "stretch2_serde", features = ["serde"] }]`, where the root package forwards the feature to `geo`. stretch3 has two `test` checks the same way, one per feature set, and its tests show the result one member gets when another turns the old `no-rounding` feature on.
- **Task 9, Shipping rates:** prerequisites `["l8-route-planner"]`. Std only. `version = "1.4.0"` and `rust-version = "1.75"` in the starter. The starter has a `tests/` suite, described in the brief as the callers' code, that passes before and after every stage. core has `checks = [test, doctest, source needs "#[non_exhaustive]"]`, with the `compile_fail` doc test the learner writes shown as a skeleton on another type. stretch1 has `checks = [test, doctest]` and a `source` check only if the doc test alone can be passed without sealing. stretch2 has `checks = [test, answer, source needs "#[deprecated("]`, and the brief says how to write the version. stretch3 has `checks = [test, source forbids "LazyLock", doctest, fmt, clippy]`, with clippy last.

### Task 10: Open the level

**Files:** Modify `content/levels.toml` (`ready = true` for level 8), `Dockerfile` (the image fetches `proptest`, `serde` and `serde_json` through the solutions' manifests, including a workspace member's), `README.md` (Status: Levels 1 to 8 complete with the challenge count; what Levels 9 and 10 hold), `docs/design.md` and `web/src/components/Home.svelte` where they say which levels are finished, `content/coverage/topics.toml` (remove Level 8's `# not yet covered` line), `docs/plans/level-8.md` (a checks table as built and an "As built" section).

- [ ] Make the edits; rebuild `web/dist` on Node 26 (`docker run --rm -v "$PWD/web":/web -w /web node:26 sh -c "npm ci && npm run check && npm run build"`, then remove `web/node_modules`).
- [ ] `scripts/check.sh` passes end to end; `rusty verify` reports no uncovered Level 1 to 8 topic.
- [ ] On a temporary server without `--all-levels`, Level 8 is available with seven challenges in order, and Levels 9 and 10 are greyed out.
- [ ] `docker build .` succeeds, and in the image Energy bill's and Route planner's solutions build with `CARGO_NET_OFFLINE=true`.
- [ ] Commit: "Open Level 8"
