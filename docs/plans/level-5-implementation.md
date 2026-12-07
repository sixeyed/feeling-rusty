# Level 5 Implementation Plan

**Goal:** Finish Level 5 with seven new challenges leading up to Highlighter, then mark the level ready.

**Architecture:** Content only. Each challenge is a folder under `content/l5-lifetimes-pointers/`, proved by `rusty verify`. The engine doesn't change. The authoring guide is updated first, so the challenges are written to the standard the Level 4 reviews settled on.

**Tech Stack:** Rust, TOML and Markdown for content; the `test`, `clippy` and `source` checks.

**Spec:** `docs/plans/level-5.md`. Read it first: it has each challenge's theme, kind, topics and four stages. Also read `docs/authoring.md`, which every challenge must follow.

## Global Constraints

- Std only: no external crates.
- Package name = challenge id; `edition = "2021"`; library crate.
- One core plus three stretches; core 10–20 minutes, 30–50 minutes in all.
- 3–7 tests per stage, descriptive names, deterministic, a few seconds at most.
- Exactly three hints per stage, graded. Hint 3 points at the place and the approach, without function bodies, finished lines, chains or the whole algorithm.
- Walkthrough 150–350 words per stage plus code. Its claims about Rust are exact.
- The learner has done Levels 1 to 4 and the Level 5 challenges before this one. Anything else a stage needs, the brief introduces. No threads, `Arc`, `Mutex` (Level 6), `unsafe`, raw pointers or `Pin` (Level 8).
- The brief names every function, type, trait and signature the tests use, shows a skeleton for each first-of-its-kind construct, and names every compiler error the learner is bound to meet, as rustc 1.100 prints it, explaining any that mention something untaught.
- Tests use only forms the learner has met by that stage.
- A `source` check goes only where one construct is the stage's teaching point and the tests can't pin it; the stage's brief states the requirement in a sentence. One added during the build is reported so the spec's table can be updated.
- A write challenge's core has the learner write real code, not only fill in one-line bodies.
- Everything is original; no scenario reuses an existing challenge's. No emojis. Plain, friendly, direct prose, British spelling.
- `starter/` is rustfmt-clean except deliberately broken code; the solution is clippy- and rustfmt-clean.
- `order` and `prerequisites` as the spec says.
- Leave no `Cargo.lock` or `target/` under `content/`.
- Work on the branch `features/level-5`.

## Review Focus

- **Lifetime errors that teach the wrong fix.** rustc's help for E0106 suggests `'static` or adding a lifetime to everything. Each lifetime stage's brief says which suggestion not to take, and its tests reject a signature that ties the result to the wrong input. Checked by compiling each stage's starting state and trying the compiler's own suggestion.
- **A stage whose lesson can be skipped.** `Rc` avoided by cloning, `RefCell` avoided by restructuring, `Box<dyn Trait>` avoided with an enum, `Cow` avoided by always allocating, typestate avoided with a runtime flag. Each must be pinned by a type in the tests' signatures or a `source` check. Checked per task with one wrong-but-plausible solution per stretch.
- **Panics as the lesson.** Band practice's `RefCell` double borrow must panic on every run of the starter, with the message the brief quotes.
- **Zero-copy claims.** Timetable's "no allocation" must be shown by a test (pointer ranges inside the original text), not asserted in prose.
- **Dyn compatibility.** Spam filter's stretch2 must fail with E0038 first, not an unrelated error.

---

### Task 1: Authoring guide

**Files:** Modify `docs/authoring.md`.

- [ ] In the hints section, state the standard: hint 1 is a nudge, hint 2 names the concept or std item, hint 3 gives the place and the approach; hint 3 never contains a function body, a finished line, a chain, or the whole algorithm in prose; each hint adds to the one before. Add one worked pair for the same stage: a hint 3 that breaks the rule and one that meets it. Take the pair from a real Level 4 stage (Paint mixer's stretch1 or Playlist's stretch1), quoting the current hint as the good example and writing the bad one.
- [ ] Add a short "What reviews keep finding" list: a skeleton for each first-of-its-kind construct; name the compiler errors the learner will meet, with the toolchain's wording; a `source` check only where the construct is the teaching point, stated in the brief; a write challenge's core has the learner write real code; tests that a wrong-but-plausible solution can't pass.
- [ ] Fix the line that says "At levels 1–3 that means loops and `match`": iterator chains are available from Level 4's Race results on, closures from Sale day.
- [ ] `scripts/check.sh` not needed; `git diff --stat` shows only `docs/authoring.md`.
- [ ] Commit: "Write the hint standard into the authoring guide"

### Task 2: Level 5 topic titles and links

**Files:** Modify `content/coverage/topics.toml` (the 21 topics with `level = 5`).

- [ ] Give each topic a `title` and two `links`, in the style of the Level 1 to 4 entries: The Rust Book first where it has a section, then std docs, Rust by Example, the Reference or the Nomicon's safe-Rust chapters. Free, official pages only. Each link must teach that topic, not a neighbour, at a section anchor where one exists.
- [ ] Check every link: HTTP 200, and any `#anchor` exists in the page.
- [ ] `cargo run -- --content content verify --only l5-highlighter` prints `ok`.
- [ ] Commit: "Add titles and reading links for the Level 5 topics"

### Tasks 3 to 9: the challenges

One task per challenge, in order. The spec's table and stage lists say what to build.

| Task | Directory | Id | Kind | `topics` |
|---|---|---|---|---|
| 3 | `content/l5-lifetimes-pointers/phrase-book/` | `l5-phrase-book` | fix-compile | `lifetimes`, `lifetime-elision`, `string-vs-str`, `dangling-references` |
| 4 | `content/l5-lifetimes-pointers/timetable/` | `l5-timetable` | write | `structs-with-references`, `zero-copy`, `cow`, `lifetimes` |
| 5 | `content/l5-lifetimes-pointers/spam-filter/` | `l5-spam-filter` | extend | `trait-objects`, `dyn-compatibility`, `returning-closures`, `box`, `closures` |
| 6 | `content/l5-lifetimes-pointers/pocket-calculator/` | `l5-pocket-calculator` | fix-compile | `box`, `unsized-types`, `deref`, `enums` |
| 7 | `content/l5-lifetimes-pointers/settings-loader/` | `l5-settings-loader` | refactor | `box-dyn-error`, `downcasting`, `trait-objects`, `question-mark-operator` |
| 8 | `content/l5-lifetimes-pointers/band-practice/` | `l5-band-practice` | fix-bug | `rc`, `refcell`, `cell`, `interior-mutability` |
| 9 | `content/l5-lifetimes-pointers/ticket-barrier/` | `l5-ticket-barrier` | write | `mem-swap-replace-take`, `drop-and-raii`, `typestate`, `phantomdata` |

**Files (each task):** create `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`, `starter/` (`Cargo.toml`, `src/`, `tests/core.rs`, `tests/stretch1.rs`, `tests/stretch2.rs`, `tests/stretch3.rs`) and `solution/src/`.

**Steps (each task):**

- [ ] Write the solution and the four test files first.
- [ ] Derive the starter from the solution for the kind, as `docs/authoring.md` says.
- [ ] Write `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`.
- [ ] `cargo run -- --content content verify --only <id>` prints `ok`.
- [ ] Run the task's Review Focus checks and record them.
- [ ] Check every hint 3 against the standard in `docs/authoring.md`.
- [ ] Commit: "Add the <title> challenge"

**Per-challenge decisions:**

- **Task 3, Phrase book:** prerequisites `["l4-playlist"]`. Stretch code ships as undeclared `src/stretchN.rs`. No struct holds a reference here; that is Timetable. `'static` is explained in one sentence (string literals) and is never the fix.
- **Task 4, Timetable:** prerequisites `["l5-phrase-book"]`. stretch3 has `checks = [test, source needs "Cow" in src/lib.rs, message "Return a Cow, and borrow when nothing changes"]`; its tests also check `matches!(x, Cow::Borrowed(_))` for an unchanged name.
- **Task 5, Spam filter:** prerequisites `["l5-timetable"]`. The starter is a small multi-module crate (`lib.rs`, `message.rs`, `rules.rs`, `filter.rs`) that works and passes its own tests; core's new rule makes core start red. The enum stays for the built-in rules; the trait arrives beside it.
- **Task 6, Pocket calculator:** prerequisites `["l5-spam-filter"]`. Stretch code ships as undeclared `src/stretchN.rs`. No parser: trees are built in code.
- **Task 7, Settings loader:** prerequisites `["l5-pocket-calculator"]`. Settings come from strings the tests pass in, not files. stretch3's tests pin a public function that returns the precise enum and an internal path that boxes.
- **Task 8, Band practice:** prerequisites `["l5-settings-loader"]`. No `Weak` and no reference cycles beyond one sentence in the walkthrough. The stretch2 panic message is quoted from rustc 1.100's std.
- **Task 9, Ticket barrier:** prerequisites `["l5-band-practice"]`. core has `checks = [test, source needs "mem::" in src/lib.rs, message "Move the value out with std::mem"]`; stretch3 has `checks = [test, source needs "PhantomData" in src/lib.rs, message "Mark the state with PhantomData"]`. The "wrong call doesn't compile" claim is shown by a doc test marked `compile_fail` in the solution and described in the brief, since an integration test can't hold code that doesn't compile.

### Task 10: Highlighter as the capstone

**Files:** Modify files under `content/l5-lifetimes-pointers/highlighter/`.

- [ ] Read the seven new challenges' briefs and walkthroughs, then Highlighter's.
- [ ] Set `order = 80`, `prerequisites = ["l5-ticket-barrier"]`.
- [ ] Cut from Highlighter's briefs and walkthroughs what the earlier challenges now teach, replacing each with a one-line pointer back. Keep every signature and every test unless a stage is now too easy; if one is, raise it by adding within the same API, and say why in the report.
- [ ] Check every hint against the standard and fix any that break it.
- [ ] `cargo run -- --content content verify --only l5-highlighter` prints `ok`.
- [ ] Commit: "Make Highlighter the Level 5 capstone"

### Task 11: Open the level

**Files:** Modify `content/levels.toml` (`ready = true` for level 5, description brought up to date), `README.md` (Status: Levels 1 to 5 complete, 34 challenges; Levels 6 to 9 have one each), `content/coverage/topics.toml` (remove Level 5's `# not yet covered` line), `docs/plans/level-5.md` (source-check table and an "As built" section).

- [ ] Make the edits.
- [ ] `scripts/check.sh` passes end to end; `rusty verify` reports no uncovered Level 1 to 5 topic.
- [ ] On a temporary server without `--all-levels`, Level 5 is available with eight challenges in order.
- [ ] Commit: "Open Level 5"
