# Writing a challenge

A challenge is a directory under `content/<level-dir>/<slug>/`. Level dirs: `l1-foundations`, `l2-ownership`, `l3-types`, `l4-traits-iterators`, `l5-lifetimes-pointers`, `l6-concurrency`, `l7-ecosystem`, `l8-advanced`, `l9-maintainer`.

```
content/l1-foundations/parking-meter/
  challenge.toml
  brief.md
  hints.md
  walkthrough.md
  starter/            a complete cargo project: Cargo.toml, src/, tests/
    tests/core.rs
    tests/stretch1.rs
    tests/stretch2.rs
    tests/stretch3.rs
  solution/           overlay: only the files that differ from starter (usually src/*)
```

## The shape of a challenge

- One core exercise plus three stretches. Core is 10–20 minutes for someone at that level; all four stages together are 30–50 minutes.
- Stage ids are fixed: `core`, `stretch1`, `stretch2`, `stretch3`.
- Each stretch builds on the same code and adds something genuinely new (a new requirement, an edge case that forces a redesign, a more idiomatic API). Not "the same again with bigger numbers".
- Everything is original. Do not reproduce exercises, examples, or text from any book or course.
- British or American spelling is fine; be consistent within a challenge. Plain, friendly, direct prose. No emojis.

## challenge.toml

```toml
id = "l1-parking-meter"          # level prefix + slug; unique
title = "Parking meter"
level = 1
kind = "write"                   # write | fix-compile | fix-bug | refactor | extend | issue
summary = "Turn coins into parking time with integer maths that can't overflow."
estimate_minutes = 40
topics = ["integers", "arithmetic", "checked-ops", "formatting"]   # kebab-case
prerequisites = []               # challenge ids, advisory

[[stage]]
id = "core"
title = "Coins to minutes"

[[stage]]
id = "stretch1"
title = "Refuse to overflow"

[[stage]]
id = "stretch2"
title = "..."

[[stage]]
id = "stretch3"
title = "..."
```

A stage's checks default to `[{ kind = "test" }]`, which runs `cargo test --test <stage id>`. Override with a `checks` array on the stage when needed:

```toml
[[stage]]
id = "stretch3"
title = "Make it idiomatic"
checks = [
  { kind = "test" },
  { kind = "clippy" },                              # cargo clippy --all-targets -- -D warnings must be clean
  { kind = "fmt" },                                 # cargo fmt --check must pass
  { kind = "doctest" },                             # cargo test --doc must pass, with at least one doc test
  { kind = "unit" },                                # cargo test --lib must pass, with at least one test in the library (src/lib.rs or its modules)
  { kind = "regression", test = "regression" },     # learner writes tests/regression.rs; it must FAIL against the pristine starter src and PASS on their code
  { kind = "answer", file = "ANSWER.txt", expect = "3f2a9c" },   # file content, trimmed, case-insensitive
  { kind = "source", file = "src/lib.rs", needs = ["HashSet"], message = "Store the guests in a HashSet" },   # the file uses every `needs` and no `forbids`, comments aside
]
```

A `source` check reads one file in the learner's workspace: every string in `needs` must appear in it and none in `forbids` (give at least one of the two). Comments are removed and runs of whitespace count as one space before matching, and a pattern that starts or ends with a letter, digit or `_` only matches whole words there, so `match` doesn't match `matches!`. The `message` is the check's title in the runner: one short imperative sentence, no full stop. `rusty verify` fails a `source` check that already passes on the starter. Use it only where the exact construct is the stage's teaching point; say the requirement in the brief; stages with several good answers stay unchecked.

## Markdown files

`brief.md`, `hints.md` and `walkthrough.md` are each split into stages with marker lines:

```markdown
Intro text shown above all stages (brief.md only): the scenario, in two or three sentences.

<!-- stage: core -->
What to build for this stage. Name the exact functions/types and signatures the tests expect.
Show one or two example calls and results.

<!-- stage: stretch1 -->
...
```

- **brief.md**: say precisely what to implement, including signatures. The learner should never have to read the tests to find out the function name. Don't teach the concept at length; link ideas in a sentence and let them work.
- **hints.md**: exactly three hints per stage, separated by a line containing only `---`. Hint 1 is a nudge (what to think about), hint 2 names the concept or std item, hint 3 points at the exact place and approach, short of pasting the answer.
- **walkthrough.md**: per stage, the "working it out": the reasoning, the stage's solution code in a ```rust block, and what the alternatives or common mistakes are. This is where the teaching happens. 150–350 words per stage plus code.

## starter/

- A normal cargo project. Package name = the challenge id. `edition = "2021"`. Prefer a library crate (`src/lib.rs`) so tests can call it.
- The starter must contain everything the learner shouldn't have to invent: `Cargo.toml` with any dependencies, the test files, and skeleton code.
- For `write`: `src/lib.rs` has a short doc comment and the core stage's signatures with `todo!()` bodies, so it compiles and the core tests fail at run time. Later stages' items are NOT stubbed — the brief gives the signature and the learner writes it.
- For `fix-compile`: the code is complete but does not compile; the errors are the lesson.
- For `fix-bug`: compiles, core tests fail.
- For `refactor`: compiles and core tests pass *except* the stage has a `clippy` check or tests that pin the new API. (Core must not be already green.)
- For `extend` / `issue`: a realistic small multi-module crate. `issue` challenges include `ISSUE.md` in the starter, written like a real bug report.
- `tests/<stage id>.rs`: integration tests for that stage only. 3–7 focused tests each, with descriptive names (`rejects_negative_amount`), because the names are shown in the UI. A stage's tests are only copied into the learner's workspace when the stage unlocks, so they may use items that don't exist yet. Tests for one stage must keep passing after later stages are done.
- Shared test helpers go in `tests/common/mod.rs`.
- External crates are fine from level 7 up. Levels 1–6 are std only. Network access must never be needed at test time; spin up a local listener inside the test instead.
- Tests must be deterministic and finish in a few seconds.

### Conventions that come up often

- **Stretches of `fix-compile` and `fix-bug` challenges.** Later stages' broken code can't be live from the start, or it would break core. Ship each stretch's code as `src/stretch1.rs` (and so on) *without* declaring the module, and have that stage's brief say "add `pub mod stretch1;` to `lib.rs`". Until the learner adds the line the stage's tests fail with an unresolved import; once they add it, earlier stages stop compiling until the new module is fixed. Say so in the brief. `cargo fmt` doesn't reach undeclared modules, so format them by hand with `rustfmt`.
- **Stubs.** Write `todo!("add up the coins in {coins:?}")` rather than a bare `todo!()`: using the parameters avoids unused-variable warnings, and the panic message tells the learner what to do.
- **Formatting.** Everything in `starter/`, tests included, must be rustfmt-clean, except code that is deliberately broken. Starters need not be clippy-clean when the clumsy code is the point.
- **Idiomatic versus the learner's level.** The solution may only use what the learner has met by that level. At levels 1–3 that means loops and `match` where an experienced developer might chain iterator adapters or use `?`; show the idiomatic form as an aside in the walkthrough.
- **Endless loops.** The runner stops a stage's tests after 30 seconds and tells the learner to look for a loop with no exit.

## solution/

Only the files that differ from the starter, at the same relative paths. With the overlay applied, every stage's tests pass, `cargo clippy --all-targets -- -D warnings` is clean, and `cargo fmt --check` passes. Write the solution the way an experienced Rust developer would: idiomatic, no needless clones, doc comments on public items.

## Levels and the Library

- `content/levels.toml` lists the levels. A level is greyed out and its challenges can't be opened until it has `ready = true`; `rusty serve --all-levels` opens everything for authoring.
- `content/coverage/topics.toml` lists every topic. Give a topic a `title` and `links` (`{ title, url }` pairs to official docs or other free, stable pages) and they appear in the Library section of every challenge that lists the topic.
- `rusty verify` fails if a ready level has a topic with no challenge, no title or no links.

## Verify

```
cargo run -- --content content verify --only l1-parking-meter
```

It checks: metadata and files are complete (four stages, three hints each, a walkthrough each); the starter's core stage does not pass, and fails in the way the kind says (a `fix-compile` starter must not compile, a `write` starter must); every `source` check fails on the starter; with the solution overlaid every stage's checks pass, including `regression` and `clippy` checks; the solution is clippy- and rustfmt-clean. A challenge isn't done until this prints `ok`.

`scripts/verify-challenge.sh <dir>` is a quicker shell-only version of the cargo checks, for use before the engine is built.
