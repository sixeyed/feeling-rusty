# Level 7 Implementation Plan

**Goal:** Split Level 7 in two, finish the new Level 7, "Programs and crates", with six challenges leading up to Inventory CLI, then mark the level ready.

**Architecture:** Content, plus a renumbering of the unfinished levels and one Dockerfile change. Each challenge is a folder under `content/l7-ecosystem/`, proved by `rusty verify`. The engine gains no new check kind; if the renumbering shows a place where the engine assumes nine levels, that is fixed in Task 1 and reported.

**Tech Stack:** Rust (std I/O, and the crates `thiserror`, `anyhow`, `chrono`, `rand`, `rayon`, `log`, `tracing`), TOML and Markdown for content; the `test`, `clippy`, `source` and `answer` checks.

**Spec:** `docs/plans/level-7.md`. Read it first: it has the level split, each challenge's theme, kind, topics and four stages, and the rules for tests that involve crates. Also read `docs/authoring.md`, which every challenge must follow.

## Global Constraints

- External crates are allowed, and only the ones a challenge's stages name in the spec, plus `serde` and `serde_json` in the capstone. Ask for a major version (`chrono = "0.4"`), never an exact pin. Turn off default features a challenge doesn't need where that shortens the build.
- No tool the learner must install: every stage works with cargo, rustc, clippy and rustfmt.
- Package name = challenge id; `edition = "2021"`; a library crate, with a thin `main.rs` only where the stage is about `main`.
- One core plus three stretches; core 10–20 minutes, 30–50 minutes in all.
- 3–7 tests per stage, descriptive names.
- Tests are deterministic and need no network. No test depends on a crate's exact output across versions: assert properties. No test sets a process environment variable or changes the working directory. Nothing is timed. Files a test writes go in a directory of its own under `std::env::temp_dir()` and are removed.
- A test that reads log or trace output installs its own collector through a helper in `tests/common/mod.rs`, in a way that tests running side by side in one process don't see each other's lines.
- Photo lab's tests follow the rules in `docs/authoring.md`, "Tests that involve threads".
- A stage's tests finish in a few seconds once the crates are built.
- Exactly three hints per stage, graded, to the standard in `docs/authoring.md`.
- Walkthrough 150–350 words per stage plus code. Its claims about Rust and about each crate are exact, and checked against the crate's current documentation.
- The learner has done Levels 1 to 6 and the Level 7 challenges before this one. Anything else a stage needs, the brief introduces. No async (Level 9), no `unsafe`, no macros of the learner's own.
- The brief names every function, type, trait and signature the tests use, shows a skeleton for each first-of-its-kind construct on something that isn't the exercise, and names every compiler error and panic message the learner is bound to meet, as rustc 1.100 prints it.
- Tests use only forms the learner has met by that stage. Test helpers that do more are described in the brief in a sentence.
- A `source` check goes only where one construct is the stage's teaching point and no test can pin it; the stage's brief states it. One added or dropped during the build is reported.
- A write challenge's core has the learner write real code.
- Everything is original; no scenario reuses an existing challenge's. No emojis. Plain, friendly, direct prose, British spelling.
- `starter/` is rustfmt-clean except deliberately broken code; the solution is clippy- and rustfmt-clean.
- `order` and `prerequisites` as the spec says.
- Leave no `Cargo.lock` or `target/` under `content/`.
- Work on the branch `features/level-7`. Never push; the controller pushes.

## Review Focus

- **Version drift.** A test that passes today and fails when `rand`, `chrono` or `rayon` publishes a minor release. Look for asserted orders from a seeded generator, asserted `Display` text of a crate's own error, and asserted debug output.
- **Shared process state.** Tests in one file run on threads of one process: a global logger, an environment variable or a current directory set by one test and read by another. Each stage's tests run 20 times with the default thread count.
- **First build.** A crate or feature that makes the first check of a stage slow for no teaching gain (`chrono` with `clock`, `tracing-subscriber` with everything, `criterion`). Report the cold build time of each challenge's solution.
- **A stage whose lesson can be skipped.** `Box<dyn Error>` where the enum is the lesson, `std::env::var` inside the library where passing the lookup in is the lesson, a hand-rolled thread pool where `par_iter` is the lesson, `println!` where `log` is the lesson. Each pinned by types in the tests' signatures, by a test, or by a `source` check.
- **Claims about crates.** What `anyhow`'s `{:#}` prints, what `#[from]` generates, what rayon guarantees about order and about `reduce`'s identity. Each checked against the crate's documentation, not from memory.

---

### Task 1: Renumber the levels, the guide, the topics and the image

**Files:** Modify `content/levels.toml`, `content/coverage/topics.toml`, `docs/authoring.md`, `Dockerfile`; rename `content/l8-advanced/` to `content/l9-advanced/` and `content/l9-maintainer/` to `content/l10-maintainer/`; create `content/l8-libraries/` only if the engine needs the directory to exist; modify whatever in `crates/` and `web/src` assumes nine levels.

- [ ] `content/levels.toml`: ten levels as in the spec's table. Level 7's title is "Programs and crates" with a description for its narrower scope; Level 8 is "Crates for other people"; neither 7 nor 8 is `ready` yet.
- [ ] Rename the two later challenges: directory, `id`, crate name, and every reference (`l8-polite-fetcher` to `l9-polite-fetcher`, `l9-issue-quoted-fields` to `l10-issue-quoted-fields`).
- [ ] `content/coverage/topics.toml`: move topics as the spec's "Which topics go where" says, renumber the old Level 8 and 9 topics to 9 and 10, and keep each level's `# not yet covered` line correct. Take `doc-tests` off Inventory CLI's topic list. Give each of the 24 Level 7 topics a `title` and two or three `links`, in the style of Levels 1 to 6: The Rust Book or the Cargo Book first where they have a section, then std docs, the crate's own docs on docs.rs, Rust by Example; each link teaches that topic at a section anchor where one exists; no two topics that one challenge will list share a link.
- [ ] Check every link: HTTP 200, and any `#anchor` exists in the page.
- [ ] `docs/authoring.md`: the level directories; a short section, "Tests that involve crates", with the rules from the spec and this plan's Global Constraints. Keep the guide's voice; about 10 to 15 lines.
- [ ] `Dockerfile`: download the crates each challenge's solution uses, not only its starter's. A solution that changes `Cargo.toml` overlays the starter's.
- [ ] `cargo run -- --content content verify` prints `ok` for every challenge; `scripts/check.sh` passes; the web UI shows ten levels (rebuild `web/dist` on Node 26 only if `web/src` changed).
- [ ] Commit: "Split Level 7 in two and renumber the levels after it"

### Tasks 2 to 7: the challenges

One task per challenge, in order. The spec's table and stage lists say what to build.

| Task | Directory | Id | Kind | `topics` |
|---|---|---|---|---|
| 2 | `content/l7-ecosystem/print-shop/` | `l7-print-shop` | refactor | `modules`, `paths`, `visibility-and-reexports`, `code-navigation-tools` |
| 3 | `content/l7-ecosystem/weather-station/` | `l7-weather-station` | write | `files-and-io`, `stdin-and-args`, `environment-variables`, `std-tour` |
| 4 | `content/l7-ecosystem/bank-import/` | `l7-bank-import` | refactor | `error-design`, `anyhow`, `thiserror` |
| 5 | `content/l7-ecosystem/rota/` | `l7-rota` | write | `external-crates`, `chrono`, `rand`, `lazy-statics` |
| 6 | `content/l7-ecosystem/photo-lab/` | `l7-photo-lab` | refactor | `rayon`, `benchmarking` |
| 7 | `content/l7-ecosystem/parcel-sorter/` | `l7-parcel-sorter` | fix-bug | `logging-and-tracing`, `debugging-tools` |

**Files (each task):** create `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`, `starter/` (`Cargo.toml`, `src/`, `tests/core.rs`, `tests/stretch1.rs`, `tests/stretch2.rs`, `tests/stretch3.rs`) and `solution/`.

**Steps (each task):**

- [ ] Write the solution and the four test files first.
- [ ] Derive the starter from the solution for the kind, as `docs/authoring.md` says.
- [ ] Write `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`.
- [ ] `cargo run -- --content content verify --only <id>` prints `ok`.
- [ ] Run the starter's failing tests 20 times and the solution's tests 20 times; record the results and the solution's cold build time.
- [ ] Run the task's other Review Focus checks and record them.
- [ ] Check every hint against the standard in `docs/authoring.md`.
- [ ] Commit: "Add the <title> challenge"

**Per-challenge decisions:**

- **Task 2, Print shop:** prerequisites `["l6-log-crunch"]`. Std only. The starter is one working `lib.rs` whose tests for the stage fail because the paths they import don't exist yet. The refactor must not change behaviour: a set of behaviour tests passes on the starter through the old paths and must still pass at every stage. stretch2 has `checks = [test, source needs "pub(crate)"]` on the file that holds the shared helper; stretch3 has `checks = [test, source needs "pub use" in src/lib.rs]`. Where a test can prove an item is not public (a `compile_fail` doc test is not available to a `test` check), say so in the report and keep the source check.
- **Task 3, Weather station:** prerequisites `["l7-print-shop"]`. Std only. The library never touches `std::env`, `stdin` or `stdout` itself: readers, writers, arguments and the environment lookup are parameters, and `main.rs` passes the real ones. stretch3's lookup is `impl Fn(&str) -> Option<String>`.
- **Task 4, Bank import:** prerequisites `["l7-weather-station"]`. `thiserror` and `anyhow`. The starter returns `Result<_, String>`. Tests match on variants and walk `source()`; where they read `anyhow`'s chain they compare the learner's own context strings, not the text of a std or crate error.
- **Task 5, Rota:** prerequisites `["l7-bank-import"]`. The starter's `Cargo.toml` has no `chrono` or `rand`; the solution overlays a `Cargo.toml` that does, and the core's brief shows `cargo add` and the line it writes. `chrono` without default features unless a stage needs one. stretch3 has `checks = [test, source forbids "lazy_static" in src/stretch3.rs]`; if the starter needs the `lazy_static` crate to compile, it is in the starter's `Cargo.toml` and the solution removes it.
- **Task 6, Photo lab:** prerequisites `["l7-rota"]`. `rayon`. The starter is correct code on scoped threads that passes its behaviour tests; core has `checks = [test, source needs "par_iter", forbids "thread::scope" and "thread::spawn"]`. stretch1's tests call the learner's `combine` function directly with the same parts grouped in different ways. stretch3 has no `criterion` dependency; the walkthrough shows the `criterion` form as text.
- **Task 7, Parcel sorter:** prerequisites `["l7-photo-lab"]`. `log` and `tracing`. Each test's collector is scoped to that test (for `tracing`, `tracing::subscriber::with_default`; for `log`, which has one global logger per process, a logger installed once that routes each line to the collector of the thread that logged it). stretch3 has `checks = [test, answer]`; the answer is a function name, and the brief says how to write it.

### Task 8: Inventory CLI as the capstone

**Files:** Modify files under `content/l7-ecosystem/inventory-cli/`.

- [ ] Read the six new challenges' briefs and walkthroughs, then Inventory CLI's.
- [ ] Set `order = 70`, `prerequisites = ["l7-parcel-sorter"]`, and the topic list in the spec's table.
- [ ] Cut from its briefs and walkthroughs what the earlier challenges now teach, replacing each with a one-line pointer back. Keep every signature and every test unless a stage is now too easy; if one is, raise it by adding within the same API, and say why in the report. Name `clap` in the walkthrough as what most programs use for arguments, with one short example as text.
- [ ] Check its tests against the Global Constraints and fix any that don't meet them.
- [ ] Check every hint against the standard and fix any that break it.
- [ ] `cargo run -- --content content verify --only l7-inventory-cli` prints `ok`; solution tests 20 times.
- [ ] Commit: "Make Inventory CLI the Level 7 capstone"

### Task 9: Open the level

**Files:** Modify `content/levels.toml` (`ready = true` for level 7), `README.md` (ten levels; Status: Levels 1 to 7 complete with the challenge count; what Levels 8 to 10 hold), `docs/design.md` and `web/src/components/Home.svelte` ("nine levels"), `content/coverage/topics.toml` (remove Level 7's `# not yet covered` line), `docs/plans/level-7.md` (checks table as built and an "As built" section).

- [ ] Make the edits; rebuild `web/dist` on Node 26 (`docker run --rm -v "$PWD/web":/web -w /web node:26 sh -c "npm ci && npm run check && npm run build"`, then remove `web/node_modules`).
- [ ] `scripts/check.sh` passes end to end; `rusty verify` reports no uncovered Level 1 to 7 topic.
- [ ] On a temporary server without `--all-levels`, Level 7 is available with seven challenges in order, and Levels 8 to 10 are greyed out.
- [ ] `docker build .` succeeds, and in the image a Level 7 solution builds with `--offline`.
- [ ] Commit: "Open Level 7"
