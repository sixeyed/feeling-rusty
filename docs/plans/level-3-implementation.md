# Level 3 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Finish Level 3 with five new challenges and a `unit` check in the engine, then mark the level ready.

**Architecture:** The engine gets one new check kind, built the same way as `doctest`. Each challenge is a folder of content under `content/l3-types/`, proved by `rusty verify`. Nothing else in the engine or UI changes.

**Tech Stack:** Rust (axum, tokio) for the engine, Svelte 4 for the UI, TOML and Markdown for content.

**Spec:** `docs/plans/level-3.md`. Read it first: it has each challenge's theme, kind, topics and four stages. Also read `docs/authoring.md`, which every challenge must follow.

## Global Constraints

- Std only: no external crates in any Level 3 challenge.
- Package name = challenge id; `edition = "2021"`; library crate.
- One core plus three stretches; core 10–20 minutes, 30–50 minutes in all.
- 3–7 tests per stage, descriptive names, deterministic, a few seconds at most.
- Exactly three hints per stage; walkthrough 150–350 words per stage plus code.
- Solutions use only what a learner has met by Level 3: loops and `match`, no iterator adapter chains, no hand-written traits other than `Default`. Method chaining means the methods on `Option` and `Result`. Show the more idiomatic form as an aside in the walkthrough (`let else` belongs there too).
- Everything is original. No emojis. Plain, friendly, direct prose.
- `starter/` is rustfmt-clean except code that is deliberately broken; the solution is clippy- and rustfmt-clean.
- Each new challenge has `prerequisites = ["l3-vending-machine"]` and the `order` from the spec.
- Work on a branch `features/level-3` off `main`. Push to `origin` (forge) only. Do not push to `github`.

## Review Focus

- **A crate with no unit tests:** the `unit` check fails with a message that says what to add; it must not pass on "running 0 tests". Pinned in Task 1.
- **A lib that doesn't compile:** the `unit` check reports a build error with the compiler output, not "no unit tests found". Pinned in Task 1.
- **Unit tests that fail:** the check fails and lists each test by name. Pinned in Task 1.
- **Order-dependent tests in Door list:** the starter's report order is random, so a test could pass by luck. Use at least 10 entries wherever order is asserted, so the starter fails every time. Checked in Task 5 by running the starter's stretch1 tests 20 times.
- **Signal box regression stage:** the bug the learner writes a test for must be one no shipped test covers, or the stage is already done before they start. Checked in Task 7.

---

### Task 1: The `unit` check

**Files:**
- Modify: `crates/feeling-rusty/src/content.rs` (the `CheckSpec` enum, next to `Doctest`)
- Modify: `crates/feeling-rusty/src/checks.rs` (next to `run_doctest`, and the `match` in `run_stage`)
- Modify: `web/src/lib/types.ts:89`, `docs/api.md:64`, `docs/authoring.md` (the `checks` example)
- Modify: `scripts/verify-challenge.sh` if it lists check kinds
- Rebuild: `web/dist`

**Interfaces:**
- Produces: `{ kind = "unit" }` in a stage's `checks` array. It runs `cargo test --lib` in the workspace. The `CheckItem` has `kind: "unit"`, `title: "Unit tests pass"`.

- [ ] **Step 1: Write the failing tests** in the `tests` module of `checks.rs`, for a pure function that decides the verdict:

```rust
#[test]
fn unit_check_fails_when_there_are_no_tests() {
    let (status, output) = unit_verdict(true, true, &[], "");
    assert_eq!(status, Outcome::Failed);
    assert_eq!(
        output,
        "No unit tests found. Add a #[cfg(test)] mod tests with at least one #[test] to src/lib.rs."
    );
}

#[test]
fn unit_check_is_a_build_error_when_nothing_ran() {
    let (status, output) = unit_verdict(false, false, &[], "error[E0308]: mismatched types");
    assert_eq!(status, Outcome::BuildError);
    assert!(output.contains("E0308"));
}

#[test]
fn unit_check_passes_and_fails_with_the_tests() {
    let (_, tests) = parse_test_output(SAMPLE);
    assert_eq!(unit_verdict(false, true, &tests, "").0, Outcome::Failed);
    let passed = vec![TestResult { name: "tests::adds".into(), status: "passed", output: None }];
    assert_eq!(unit_verdict(true, true, &passed, "").0, Outcome::Passed);
}
```

- [ ] **Step 2: Run them.** `cargo test -p feeling-rusty unit_check`. Expected: fails to compile, `unit_verdict` not found.
- [ ] **Step 3: Implement** `fn unit_verdict(success: bool, tests_ran: bool, tests: &[TestResult], stderr: &str) -> (Outcome, String)` and `async fn run_unit(dir: &Path, env: &CheckEnv) -> CheckItem`, add `CheckSpec::Unit`, and wire it into `run_stage`. `run_unit` uses `cargo(dir, env, &["test", "--lib"], BUILD_TIMEOUT)` and `parse_test_output`. A failed run with tests puts the cargo stdout in `output`, as `run_doctest` does.
- [ ] **Step 4: Run the tests.** `cargo test -p feeling-rusty`. Expected: all pass.
- [ ] **Step 5: Update the three docs/type files**, then `cd web && npm run build`.
- [ ] **Step 6: Commit.** "Add a unit check that runs the tests inside lib.rs"

### Task 2: Level 3 topic titles and links

**Files:**
- Modify: `content/coverage/topics.toml` (the 22 topics with `level = 3`)
- Modify: `content/l3-types/vending-machine/challenge.toml` (add `order = 10`)

- [ ] **Step 1:** Give each of the 22 topics a `title` and two `links`, in the style of the Level 1 entries: The Rust Book first where it has a section, then std docs or Rust by Example. Free, official pages only.
- [ ] **Step 2: Check every link.** Fetch each URL and confirm a 200, and that any `#anchor` exists in the page. Expected: no failures.
- [ ] **Step 3:** `cargo run -- --content content verify --only l3-vending-machine`. Expected: `ok`.
- [ ] **Step 4: Commit.** "Add titles and reading links for the Level 3 topics"

### Tasks 3 to 7: the challenges

One task per challenge, in this order. Each follows the same steps; the spec's table and stage lists say what to build.

| Task | Directory | Id | Kind | `topics` to add to the vending machine's style of list |
|---|---|---|---|---|
| 3 | `content/l3-types/kitchen-scales/` | `l3-kitchen-scales` | refactor | `newtype`, `tuple-structs`, `standard-derives`, `default-trait`, `structs`, `result` |
| 4 | `content/l3-types/left-luggage/` | `l3-left-luggage` | fix-compile | `generics`, `method-chaining`, `structs`, `impl-blocks`, `option`, `result` |
| 5 | `content/l3-types/door-list/` | `l3-door-list` | fix-bug | `hashset`, `btreemap`, `if-let-while-let`, `hashmap`, `option` |
| 6 | `content/l3-types/print-room/` | `l3-print-room` | write | `vecdeque`, `binaryheap`, `if-let-while-let`, `standard-derives`, `structs`, `enums` |
| 7 | `content/l3-types/signal-box/` | `l3-signal-box` | fix-bug | `panic-vs-result`, `enum-casting`, `testing-unit-and-integration`, `enums`, `result`, `pattern-matching` |

**Files (each task):** create `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`, `starter/` (`Cargo.toml`, `src/`, `tests/core.rs`, `tests/stretch1.rs`, `tests/stretch2.rs`, `tests/stretch3.rs`) and `solution/src/`.

**Steps (each task):**

- [ ] **Step 1: Write the solution and the four test files first**, so the tests are known to pass against real code.
- [ ] **Step 2: Derive the starter from the solution** for the kind, as `docs/authoring.md` says. For Left luggage (fix-compile), stretch code ships as undeclared `src/stretch1.rs` and so on, and the brief tells the learner to add the `pub mod` line.
- [ ] **Step 3: Write `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`.** The brief names every function, type and signature the tests use.
- [ ] **Step 4: Verify.** `cargo run -- --content content verify --only <id>`. Expected: `ok`.
- [ ] **Step 5: Commit.** "Add the <title> challenge"

**Per-challenge decisions the spec leaves open:**

- **Task 3, Kitchen scales:** the core tests call the new API (`Grams(250)`, `Millilitres(100)`), so the starter fails to compile against them until the learner adds the types. That's how a refactor's core starts red. stretch2 adds `{ kind = "clippy" }`, which rejects a hand-written `Default` that could be derived; stretch2's `Settings` therefore has one field whose default isn't the type's zero value, so the hand-written impl is needed.
- **Task 4, Left luggage:** stretch3 (method chaining) is a rewrite, so its stage has `checks = [{ kind = "test" }, { kind = "clippy" }]` and the shipped `src/stretch3.rs` uses nested `match`es that clippy's `manual_map` and related lints reject.
- **Task 5, Door list:** every test that asserts order uses at least 10 entries. Extra step after Step 2: run the starter's stretch1 tests 20 times in a loop and confirm they fail every time.
- **Task 6, Print room:** the job type derives `Ord`; field order decides the ordering, and the walkthrough says so.
- **Task 7, Signal box:** stretch3 has `checks = [{ kind = "test" }, { kind = "regression", test = "regression" }, { kind = "unit" }]`. The starter ships a bug that no shipped test touches (the top code in the range decodes to the wrong signal), described in the stretch3 brief as a short bug report. Extra step after Step 2: run every shipped test file against the starter with only that bug left in, and confirm they all pass.

### Task 8: Open the level

**Files:**
- Modify: `content/levels.toml` (`ready = true` for level 3)
- Modify: `README.md` (the Status section: Levels 1 to 3 complete, 19 challenges)

- [ ] **Step 1:** Set `ready = true` and update the README.
- [ ] **Step 2: Full verify.** `cargo run -- --content content verify`. Expected: every challenge `ok`, no uncovered topic reported for levels 1 to 3.
- [ ] **Step 3: Try it in the app.** Build the release binary (touch `crates/feeling-rusty/src/main.rs` and `api.rs` first so the embedded content refreshes), run `rusty serve --no-open` with a temporary `--home` and `--data`, open Level 3, and work Signal box to stretch3 with the solution's code. Expected: all three stretch3 checks show and pass.
- [ ] **Step 4: Commit.** "Open Level 3"

### Not in this plan: the release

Releasing 0.1.3 pushes to GitHub and changes the house cluster. Both need Elton's go-ahead when the branch is ready.
