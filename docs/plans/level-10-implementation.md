# Level 10 "Advanced Rust" Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task.

**Goal:** Build the eight Level 10 challenges, a `miri` check kind with a pinned nightly in the image, and open the level.

**Architecture:** Content only, except the `miri` check: challenges under `content/l10-advanced/`, each a library crate with `challenge.toml`, `brief.md`, `hints.toml`, `walkthrough.md`, `starter/`, `solution/` and per-stage tests, as in Levels 2 to 9. The engine gains one check kind that runs `cargo +<pinned nightly> miri test` and is skipped, with instructions, when that toolchain is missing.

**Tech Stack:** Rust 1.100 stable; a pinned nightly with the `miri` component; `syn`, `quote`, `proc-macro2` (Name badge only).

**Spec:** `docs/plans/level-10.md`

## Global Constraints

- External crates: `syn` (features `derive`), `quote` and `proc-macro2`, in Name badge's member crate only. Every other challenge has no dependencies. Ask for a major version, never an exact pin.
- No tool the learner must install: every stage's required checks work with cargo, rustc, clippy and rustfmt on stable. The `miri` check is the one exception and never decides a pass on its own.
- Package name = challenge id; a library crate. `edition = "2021"`, except Leaky tap and Phrase book, which use `edition = "2024"` because what that edition changed (`static mut` references, `unsafe extern`, `#[unsafe(no_mangle)]`) is part of the lesson; their briefs say so.
- Tests are deterministic: no network, nothing timed, no real randomness (a seeded generator written in the test), no process environment variable or working directory changed by a test. A test that swaps the panic hook or uses a global allocator or a `static` says in the brief why its tests can't share state, and is written so parallel test threads can't disturb it (one test per file, a lock, or per-thread counting).
- No test's result may depend on undefined behaviour doing any particular thing. A stage about a UB bug is pinned by something defined: a debug assertion in std, a type in a signature, a clippy lint, the `miri` check, or a `source` check, and the report says which.
- No C compiler, no `cc` crate, no `build.rs`. FFI calls only C library functions already linked on macOS and Linux (`strlen` and the like), declared by hand.
- Every `unsafe` block in a starter or solution has a `// SAFETY:` comment, and every `unsafe fn` a `# Safety` section. Solutions pass under Miri where the task says the challenge has a `miri` check.
- Walkthrough 150–350 words per stage plus code. Its claims about Rust, the standard library, Miri, `syn` and `quote` are exact, and checked against the current documentation (the Reference, the Rustonomicon, std docs, the Little Book of Rust Macros, docs.rs), not from memory, for rustc 1.100 and the versions cargo resolves today.
- The learner has done Levels 1 to 9 and the Level 10 challenges before this one. Anything else a stage needs, the brief introduces.
- One core plus three stretches; core 10–20 minutes, 30–50 minutes in all.
- 3–7 tests per stage, descriptive names.
- Exactly three hints per stage, graded, to the standard in `docs/authoring.md`. Hint 3 doesn't list every step or state the conclusion.
- The brief names every function, type, trait and signature the tests use, shows a skeleton for each first-of-its-kind construct on something that isn't the exercise, and names every compiler error, lint message and panic message the learner is bound to meet, as the installed rustc and clippy print it.
- Tests use only forms the learner has met by that stage. Test helpers that do more are described in the brief in a sentence.
- A `source` check goes only where one construct is the stage's teaching point and no test or lint can pin it; the stage's brief states it; it accepts every reasonable spelling. One added or dropped during the build is reported.
- A stage's lesson can't be skipped: each is pinned by types in the tests' signatures, by a test, by a lint check, or by a `source` check. The report names the pin for each stage, and anything the tests can't see.
- A write challenge's core has the learner write real code.
- Everything is original; no scenario reuses an existing challenge's (see the titles under `content/`). No emojis. Plain, friendly, direct prose, British spelling.
- `starter/` is rustfmt-clean except deliberately broken code; the solution is clippy- and rustfmt-clean.
- `order` and `prerequisites` as the spec says.
- Leave no `Cargo.lock` or `target/` under `content/`.
- Work on the branch `features/level-10`. Commit by path only (`git commit -m ... -- <paths>`); never push.

## Review Focus

- **A test that passes or fails by luck.** A test whose result depends on what undefined behaviour happens to do, on memory layout, on the allocator, on test threads sharing a hook, a `static` or an allocation counter. Run the solution's tests and the starter's failing tests 30 times each, on macOS and in the Linux image.
- **A check that passes with the lesson skipped.** A `Vec` where the const-generic array is the lesson, a function where the macro is, a hand-written impl where the derive is, safe indexing where the stage is about raw pointers, `unsafe` kept where the fix is to remove it, a `static mut` wrapped rather than replaced. Each is pinned, and the pin is reported.
- **Differences between platforms and toolchains.** `c_char` is signed on some targets and unsigned on others; symbol names, `strlen`'s linkage, backtrace contents and panic message formats differ between macOS and Linux and between debug and release. Tests assert only what holds on both.
- **Compile time and the offline image.** `syn` must build from the image's cache with no network, and a first run of Name badge must finish inside the build limit.
- **Claims about tooling.** What is and isn't undefined behaviour, what `const fn` allows in 1.100, macro hygiene, what Miri can and can't detect, what crosses an FFI boundary safely. Each checked against the documentation.

---

### Task 1: Probes, topics and the guide

**Files:** Modify `content/coverage/topics.toml`, `docs/authoring.md`. No engine change in this task.

- [ ] Probe the engine with throwaway challenges in a temporary content directory outside the repo, through `cargo run -- --content <tmp> verify` and the runner's API on a temporary server, on macOS and in the image. Record each result:
  (a) one stage with two `test` checks, one with `features = ["x"]` and one without: both run and both count;
  (b) a starter and solution containing `unsafe`, a `clippy` check with `#![deny(clippy::undocumented_unsafe_blocks, clippy::missing_safety_doc)]`: accepted, and the lint fires on the starter;
  (c) a starter with a proc-macro member crate using `syn` and `quote`, a doc test marked `compile_fail` under a `doctest` check: builds, and how long the first build takes; what the image's offline cache needs;
  (d) `edition = "2024"` in a starter: accepted by verify and the image;
  (e) a test file with `#[global_allocator]` counting allocations per thread: stable counts over 30 runs with parallel tests;
  (f) a test that sets a panic hook: what the runner shows, and whether tests in one file disturb each other;
  (g) `extern "C" { fn strlen(..) }` declared by hand links on macOS and Linux with no `libc` crate.
- [ ] Find the newest nightly that has the `miri` component for `aarch64-apple-darwin`, `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`. Install it in a copy of the image with `rustup toolchain install <date> --profile minimal --component miri` plus `cargo miri setup`, and record the image size before and after, and how long `cargo miri test` takes on a ten-test crate, first run and second. Do not change the Dockerfile.
- [ ] Give each of the 19 Level 10 topics a `title` and two or three `links`, in the style of Levels 1 to 9. Check every link: HTTP 200, and any `#anchor` exists in the page.
- [ ] `docs/authoring.md`: a short section, "Tests in an unsafe or macro challenge", with the rules from this plan's Global Constraints that an author needs; 10 to 15 lines; and the level directory list updated.
- [ ] `cargo run -- --content content verify` still prints `ok` for every challenge.
- [ ] Commit: "Give the Level 10 topics titles and reading links"

### Task 2: The `miri` check

**Files:** `crates/feeling-rusty/src/` (checks, verify, the API types), `rust-toolchain.toml` or a new pin file, `Dockerfile`, `docs/api.md`, `docs/authoring.md`, tests.

**Interfaces — Produces:** in `challenge.toml`, a stage check `{ kind = "miri" }` with the optional keys `target` and `features` that `test` has.

- [ ] The nightly is pinned by date in one place in the repo, read by the engine, the Dockerfile and CI.
- [ ] The check runs the stage's tests under Miri with that toolchain, in the same process group and with the same stop and output handling as `test`, under a limit suited to Miri (Task 1's timings decide it).
- [ ] When the toolchain or component is missing, the check's result is a new status, skipped, with a message giving the exact `rustup` command. A skipped check never fails a stage and never passes one alone: a stage needs at least one check that is not `miri`, and verify rejects a challenge that breaks that.
- [ ] When it runs and Miri reports undefined behaviour, the stage fails and the learner sees Miri's report.
- [ ] `rusty verify` runs `miri` checks when the toolchain is present (starter fails or is not required to, as the stage declares; solution passes) and says so when it skipped them. CI installs the nightly so they run there.
- [ ] The image installs the pinned nightly with Miri, with its sysroot built at image build time so no network is needed at run time, readable by the runtime user.
- [ ] The web page shows a skipped check distinctly from passed and failed. This is the only `web/` change; rebuild `web/dist`.
- [ ] Tests first, for: runs and passes; reports UB; skipped when missing (toolchain name overridden in the test); a stage with only a `miri` check is rejected.
- [ ] `scripts/check.sh` passes. Commit: "Add a miri check that runs when the pinned nightly is installed"

### Tasks 3 to 10: the challenges

One task per challenge. The spec's table and stage lists say what to build.

| Task | Directory | Id | Kind | Order | `topics` |
|---|---|---|---|---|---|
| 3 | `content/l10-advanced/seating-plan/` | `l10-seating-plan` | write | 10 | `const-generics`, `const-fn`, `higher-ranked-trait-bounds` |
| 4 | `content/l10-advanced/smoke-alarm/` | `l10-smoke-alarm` | extend | 20 | `attributes`, `cfg`, `panic-hooks-and-backtraces` |
| 5 | `content/l10-advanced/recipe-card/` | `l10-recipe-card` | write | 30 | `declarative-macros`, `reading-macros` |
| 6 | `content/l10-advanced/name-badge/` | `l10-name-badge` | write | 40 | `procedural-macros` |
| 7 | `content/l10-advanced/coat-check/` | `l10-coat-check` | write | 50 | `unsafe-basics`, `raw-pointers`, `unsafe-invariants-and-safety-docs` |
| 8 | `content/l10-advanced/leaky-tap/` | `l10-leaky-tap` | fix-bug | 60 | `undefined-behaviour`, `maybeuninit`, `static-mut`, `miri` |
| 9 | `content/l10-advanced/phrase-book/` | `l10-phrase-book` | extend | 70 | `ffi-strings` |
| 10 | `content/l10-advanced/parcel-scanner/` | `l10-parcel-scanner` | fix-bug | 80 | `fuzzing`, `profiling` |

Each task:

- [ ] Read `docs/authoring.md`, the spec's stages for this challenge, and one finished challenge of the same kind from Level 9 as the model for layout and tone.
- [ ] Write solution and tests first; confirm each stage's tests pass on the solution and fail on the starter for the reason the stage teaches.
- [ ] Coat check and Leaky tap carry a `miri` check on every stage that has `unsafe`; Phrase book on stages Miri supports (it can't call foreign functions: say which stages and why). Leaky tap stretch 3 is the stage where only Miri sees the bugs: its required check is a `source` or clippy pin as the constraints allow, and the brief tells a learner without the nightly how to read Miri's report as shown.
- [ ] Brief, hints and walkthrough to the constraints. Try to pass each stage with the lesson skipped and record what stopped you.
- [ ] `cargo run -- --content content verify --only <id>` prints `ok`; solution tests 30 runs on macOS and in the image.
- [ ] Commit: "Add <Title>, a Level 10 challenge on <topics>"

### Task 11: Open the level

- [ ] `content/levels.toml`: Level 10 `ready = true`. README, `docs/design.md` and the page's counts updated; `web/dist` rebuilt if the page changed.
- [ ] `docs/plans/level-10.md`: "Checks as built" and "As built".
- [ ] `scripts/check.sh` passes; no Level 10 topic uncovered; the image builds and every Level 10 solution passes in it with no network, `miri` checks included.
- [ ] Commit: "Open Level 10"
