# Plan: finish Level 3, "Your own types"

Status: approved 2026-12-07.

## Goal

Level 3 has one challenge (the vending machine) and 22 planned topics. This plan adds five challenges so every topic is covered, then marks the level ready and releases it.

It keeps the Level 2 shape: one core plus three stretches, 30 to 50 minutes each, a mix of kinds, std only. That may change once there's feedback from working through Levels 1 and 2.

## Not in this plan

- Levels 4 to 9.
- Changes to the vending machine challenge.
- Publishing to crates.io.

## The challenges

| Order | Id | Kind | Topics it adds | Idea |
|---|---|---|---|---|
| 10 | `l3-vending-machine` | write | (exists) | |
| 20 | `l3-kitchen-scales` | refactor | newtype, tuple structs, standard derives, Default | A recipe scaler passes bare `u32`s around for grams and millilitres, and mixes them up. Wrap them in newtypes so the compiler catches the mix-up. |
| 30 | `l3-left-luggage` | fix-compile | generics, method chaining | A luggage office written for suitcases is being made generic, and it doesn't compile: missing bounds, mismatched type parameters. |
| 40 | `l3-door-list` | fix-bug | HashSet, BTreeMap, `if let` | An event's door list lets the same guest in twice and prints its report in a different order each run. The fix is the right collection. |
| 50 | `l3-print-room` | write | VecDeque, BinaryHeap, `while let` | A print room takes jobs in order, then urgent jobs jump the queue. |
| 60 | `l3-signal-box` | fix-bug | panic vs Result, enum casting, unit and integration tests | A decoder for one-byte signal codes panics on bad input. Make failures values, keep panics for real bugs, and write the test that proves the fix. |

Each new challenge also reuses the vending machine's topics (structs, enums, `match`, Option, Result), so they get repeated practice. `l3-vending-machine` is the prerequisite for all five.

### Stages

**Kitchen scales** (refactor)
- core: `Grams` and `Millilitres` tuple structs replace the bare numbers.
- stretch1: derive what the tests need (`Debug`, `Clone`, `Copy`, `PartialEq`, `PartialOrd`) and learn what each one buys.
- stretch2: a `Settings` struct with `Default`, derived and then written by hand.
- stretch3: a newtype with a rule: `Servings` that can't be zero, built through a constructor that returns `Result`.

**Left luggage** (fix-compile)
- core: `Locker<T>` and its `impl<T>` block.
- stretch1: functions that need a bound (`T: PartialOrd`, `T: Clone`).
- stretch2: two type parameters, `Ticket<K, V>`.
- stretch3: replace nested `match`es on Option and Result with `map`, `and_then`, `ok_or`, `unwrap_or`.

**Door list** (fix-bug)
- core: guests admitted twice; `Vec` becomes `HashSet`.
- stretch1: the report order changes each run; `HashMap` becomes `BTreeMap`.
- stretch2: who's on the list but hasn't arrived, and gatecrashers: set difference and intersection.
- stretch3: lookups that quietly do nothing; `if let` and `let else` in place of `unwrap_or_default`.

**Print room** (write)
- core: a first-in, first-out queue with `VecDeque`.
- stretch1: run the queue dry with `while let`.
- stretch2: urgent jobs first, with `BinaryHeap` and a derived `Ord`.
- stretch3: equal priority keeps arrival order (a sequence number, `Reverse`).

**Signal box** (fix-bug)
- core: `Signal::from_code(u8)` returns `Result` and stops panicking; `as u8` goes the other way.
- stretch1: decode a whole message; the first bad byte is an error that says where.
- stretch2: decide which failures stay panics (a broken invariant) and say so with `expect` and `assert!`.
- stretch3: write `tests/regression.rs` for a reported bug (the `regression` check), and a unit test module in `lib.rs`.

## Other work

- Give all 22 Level 3 topics a `title` and `links` in `content/coverage/topics.toml`.
- Set `ready = true` for Level 3 in `content/levels.toml`.
- Release as 0.1.3: the `0.1` image tag picks it up.

## Done when

- `rusty verify` prints `ok` for all six Level 3 challenges and reports no uncovered Level 3 topic.
- Level 3 opens in the app without `--all-levels`.

## Engine change: a `unit` check

Stage checks only run integration tests (`cargo test --test <stage>`), so nothing can confirm a learner wrote unit tests in `lib.rs`. Add a check kind `unit`: it runs `cargo test --lib` and passes when the tests pass and there is at least one, the same rule the `doctest` check uses. Signal box stretch3 uses it. `docs/authoring.md` and `rusty verify` cover it.

## Other shapes considered

- **One topic per challenge:** 14 short challenges. Rejected: a challenge needs three stretches that each add something new, and one topic rarely stretches that far.
- **Three big challenges:** fewer themes to write. Rejected: each would run well past 50 minutes.

## As built

Where the challenges ended up differing from the plan above:

- **Kitchen scales:** `Clone` and `Copy` are derived in the core stage, not stretch1, because the core's `dough_summary` uses a value twice.
- **Signal box:** the core keeps `from_code`'s `Result` signature and fixes a panic inside it, because the starter and the learner's regression test must compile against the original code. Stretch3's checks are `test`, `regression` and `unit`.
- **Prerequisites:** Left luggage and Print room list earlier Level 3 challenges as prerequisites as well as the vending machine, because their briefs build on what those challenges teach.
