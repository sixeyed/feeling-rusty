# Level 4 Implementation Plan

**Goal:** Finish Level 4 with six new challenges leading up to Playlist, then mark the level ready.

**Architecture:** Content only. Each challenge is a folder under `content/l4-traits-iterators/`, proved by `rusty verify`. The engine doesn't change.

**Tech Stack:** Rust, TOML and Markdown for content; the `test`, `clippy` and `source` checks.

**Spec:** `docs/plans/level-4.md`. Read it first: it has each challenge's theme, kind, topics and four stages. Also read `docs/authoring.md`, which every challenge must follow.

## Global Constraints

- Std only: no external crates.
- Package name = challenge id; `edition = "2021"`; library crate.
- One core plus three stretches; core 10–20 minutes, 30–50 minutes in all.
- 3–7 tests per stage, descriptive names, deterministic, a few seconds at most.
- Exactly three hints per stage. Hint 3 points at the place and the approach, without function bodies, finished lines or the whole algorithm.
- Walkthrough 150–350 words per stage plus code. Its claims about Rust are exact.
- The learner has done Levels 1 to 3 and the Level 4 challenges before this one. Anything else a stage needs, the brief introduces. No trait objects, `Box`, or lifetime annotations (Level 5); where a signature needs `+ '_`, the brief gives it and says it's explained later.
- The brief names every function, type, trait and signature the tests use, and every compiler error the learner is bound to meet, explaining any that mention something untaught.
- Tests use only forms the learner has met by that stage.
- A `source` check goes only where the spec's table lists one, and the stage's brief states the requirement in a sentence.
- Everything is original; no scenario reuses an existing challenge's. No emojis. Plain, friendly, direct prose.
- `starter/` is rustfmt-clean except deliberately broken code; the solution is clippy- and rustfmt-clean.
- `order` and `prerequisites` as the spec says.
- Leave no `Cargo.lock` or `target/` under `content/`.
- Work on the branch `features/level-4`.

## Review Focus

- **A stage whose lesson can be skipped.** Each stretch must need its construct: a trait bound the tests can only satisfy generically, a `HashSet` or `BTreeMap` that misbehaves until the contract holds, a closure that must be `FnMut` or `FnOnce` to compile. Checked per task by trying one wrong-but-plausible solution against the stage's tests.
- **Compiler errors that teach the wrong thing.** In the two fix-compile challenges, each stage's errors must be the ones the brief names, on the pinned toolchain. Checked by compiling each stage's starting state.
- **The orphan rule and blanket impl stages** (Museum labels) must fail with E0117 and E0119, not with an unrelated error first.
- **Tape measure's contract bugs** must fail every run, not by luck: a hash that disagrees with `Eq` must be shown with values the starter's `Hash` is certain to split.
- **Race results** must not be passable by moving a `for` loop into another file or a helper: the source check covers the stage's file and the tests pin the results.

---

### Task 1: Level 4 topic titles and links

**Files:** Modify `content/coverage/topics.toml` (the 25 topics with `level = 4`).

- [ ] Give each topic a `title` and two `links`, in the style of the Level 1 to 3 entries: The Rust Book first where it has a section, then std docs, Rust by Example or the Reference. Free, official pages only. The link must teach that topic, not a neighbour.
- [ ] Check every link: HTTP 200, and any `#anchor` exists in the page.
- [ ] `cargo run -- --content content verify --only l4-playlist` prints `ok`.
- [ ] Commit: "Add titles and reading links for the Level 4 topics"

### Tasks 2 to 7: the challenges

One task per challenge, in order. The spec's table and stage lists say what to build.

| Task | Directory | Id | Kind | `topics` |
|---|---|---|---|---|
| 2 | `content/l4-traits-iterators/hire-shop/` | `l4-hire-shop` | write | `traits`, `default-methods`, `display`, `trait-bounds`, `where-clauses`, `generics` |
| 3 | `content/l4-traits-iterators/paint-mixer/` | `l4-paint-mixer` | fix-compile | `from-into`, `try-from`, `fromstr`, `asref-borrow`, `question-mark-operator`, `newtype` |
| 4 | `content/l4-traits-iterators/tape-measure/` | `l4-tape-measure` | fix-bug | `operator-traits`, `eq-hash-ord-contracts`, `associated-consts`, `hashset`, `btreemap` |
| 5 | `content/l4-traits-iterators/museum-labels/` | `l4-museum-labels` | fix-compile | `generic-impls`, `blanket-impls`, `orphan-rule`, `supertraits`, `display`, `newtype` |
| 6 | `content/l4-traits-iterators/sale-day/` | `l4-sale-day` | write | `closures`, `fn-traits`, `impl-trait` |
| 7 | `content/l4-traits-iterators/race-results/` | `l4-race-results` | refactor | `iterator-adapters`, `iterator-laziness`, `collect-and-fromiterator`, `intoiterator-for-references`, `closures` |

**Files (each task):** create `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`, `starter/` (`Cargo.toml`, `src/`, `tests/core.rs`, `tests/stretch1.rs`, `tests/stretch2.rs`, `tests/stretch3.rs`) and `solution/src/`.

**Steps (each task):**

- [ ] Write the solution and the four test files first.
- [ ] Derive the starter from the solution for the kind, as `docs/authoring.md` says.
- [ ] Write `challenge.toml`, `brief.md`, `hints.md`, `walkthrough.md`.
- [ ] `cargo run -- --content content verify --only <id>` prints `ok`.
- [ ] Run the task's Review Focus check and record it.
- [ ] Commit: "Add the <title> challenge"

**Per-challenge decisions:**

- **Task 2, Hire shop:** prerequisites `["l3-left-luggage"]`. stretch3 has `checks = [test, source needs "where" in src/lib.rs, message "Write the bounds in a where clause"]`. No `Vec` of mixed types: that needs trait objects.
- **Task 3, Paint mixer:** prerequisites `["l4-hire-shop"]`. Stretch code ships as undeclared `src/stretchN.rs`. stretch2's walkthrough refers back to Signal box, where `?` couldn't convert an error.
- **Task 4, Tape measure:** prerequisites `["l4-paint-mixer"]`. The starter's hand-written `PartialEq`, `Hash` and `Ord` compare raw fields. The fix normalises (to total inches, or by carrying) so all three agree; the walkthrough says when deriving is right and when it isn't.
- **Task 5, Museum labels:** prerequisites `["l4-tape-measure"]`. Stretch code ships as undeclared `src/stretchN.rs`. stretch3's fix removes the hand-written impls the blanket impl makes redundant.
- **Task 6, Sale day:** prerequisites `["l4-museum-labels"]`. stretch2 has `checks = [test, source needs "move" in src/lib.rs, message "Move the voucher into the closure"]`. No `Box<dyn Fn>`: store closures in generic structs (`struct Rule<F>`), or pass them as `impl Fn`.
- **Task 7, Race results:** prerequisites `["l4-sale-day"]`. One source file per stage (`src/lib.rs` for core, then `src/stretch1.rs` and so on, declared from the start since they compile). Every stage has `checks = [test, clippy, source forbids "for" in that stage's file, message "Use iterator methods, not for loops"]`. The starter's loops are correct and pass the tests; core starts red through the source check and through tests that pin a new signature returning `impl Iterator`.

### Task 8: Playlist as the capstone

**Files:** Modify files under `content/l4-traits-iterators/playlist/`.

- [ ] Read the six new challenges' briefs and walkthroughs, then Playlist's.
- [ ] Set `order = 70`, `prerequisites = ["l4-race-results"]`, and add `associated-types` to `topics` if its last stage genuinely exercises it; if not, strengthen that stage until it does.
- [ ] Cut from Playlist's briefs and walkthroughs what the earlier challenges now teach, replacing each with a one-line pointer back ("as in Hire shop"). Keep every signature and every test unless a stage is now too easy; if one is, raise it and say why in the report.
- [ ] `cargo run -- --content content verify --only l4-playlist` prints `ok`.
- [ ] Commit: "Make Playlist the Level 4 capstone"

### Task 9: Open the level

**Files:** Modify `content/levels.toml` (`ready = true` for level 4), `README.md` (Status: Levels 1 to 4 complete, 26 challenges; Levels 5 to 9 have one each).

- [ ] Make the two edits.
- [ ] `scripts/check.sh` passes end to end; `rusty verify` reports no uncovered Level 4 topic.
- [ ] On a temporary server without `--all-levels`, Level 4 is available with seven challenges, and Race results' core shows the source check failing on the starter and passing on the solution.
- [ ] Commit: "Open Level 4"
