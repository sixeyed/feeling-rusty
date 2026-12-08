# Plan: finish Level 4, "Traits, iterators and closures"

Status: built.

## Goal

Level 4 has one challenge (Playlist) and 25 planned topics, 16 of them with no challenge. This plan adds six challenges that each introduce part of the level, and keeps Playlist as the capstone that uses all of it together.

It keeps the shape of Levels 2 and 3: one core plus three stretches, 30 to 50 minutes, a mix of kinds, std only.

## Not in this plan

- Levels 5 to 9.
- Trait objects, `Box`, and lifetime annotations: those are Level 5. No Level 4 signature needed a lifetime annotation, so none appears.
- A release.

## The challenges

| Order | Id | Kind | Topics | Idea |
|---|---|---|---|---|
| 10 | `l4-hire-shop` | write | traits, default methods, Display, trait bounds, `where` clauses | A tool hire shop: ladders, drills and vans are different types that can all be hired. One trait says what "can be hired" means. |
| 20 | `l4-paint-mixer` | fix-compile | `From`/`Into`, `TryFrom`, `FromStr`, `AsRef`/`Borrow` | A paint shop's colour code is written with `.into()`, `.parse()` and `?` everywhere, and none of the conversions exist yet. |
| 30 | `l4-tape-measure` | fix-bug | operator traits, the `Eq`/`Hash`/`Ord` contracts, associated consts | Lengths in feet and inches add up wrong, and two equal lengths count as different in a set. |
| 40 | `l4-museum-labels` | fix-compile | generic impls, blanket impls, the orphan rule, supertraits | A museum's label printer is being generalised from one exhibit type to anything printable, and the compiler objects. |
| 50 | `l4-sale-day` | write | closures, `Fn`/`FnMut`/`FnOnce`, `impl Trait` | A shop's discount rules are closures: passed in, kept, counted, used once, and returned from functions. |
| 60 | `l4-race-results` | refactor | iterator adapters, laziness, `collect`, iterating by reference | A race timing program written with the loops of Levels 1 to 3, rewritten as iterator chains. |
| 70 | `l4-playlist` | write | (exists) writing your own iterator, associated types | The capstone: traits, conversions, closures and iterators in one program. |

Prerequisites chain in order: each challenge lists the one before it, and Hire shop lists `l3-left-luggage` (generics and bounds).

### Stages

**Hire shop** (write)
- core: a `Hire` trait with `daily_rate`, implemented for two structs.
- stretch1: a default method, `quote(days)`, and one type that overrides it.
- stretch2: `Display` for each type, and a generic `invoice<T: Hire + Display>`.
- stretch3: `where` clauses and two type parameters: `dearer<A, B>` and a `Fleet<T>` whose methods need `T: Hire`.

**Paint mixer** (fix-compile)
- core: `From<(u8, u8, u8)> for Rgb` and what `.into()` needs to compile.
- stretch1: `TryFrom<u32>` for a packed colour that might be out of range.
- stretch2: `FromStr` for `"#ff8800"`, and `From` between error types so `?` converts them. This is the answer to the `?` that couldn't convert in Signal box.
- stretch3: `AsRef<str>` so functions take `&str` or `String`, and `Borrow<str>` so a map keyed by a `Name` newtype can be looked up with a `&str`.

**Tape measure** (fix-bug)
- core: `Add` and `Sub` that carry inches into feet; `Mul<u32>` and `AddAssign`.
- stretch1: `PartialEq` that says 1 ft 12 in equals 2 ft.
- stretch2: `Hash` that agrees with `Eq`, shown by a `HashSet` that stops holding duplicates.
- stretch3: `Ord` that agrees with `Eq`, shown by sorting and a `BTreeMap`; associated consts (`Length::ZERO`, `INCHES_PER_FOOT`) replace the magic numbers.

**Museum labels** (fix-compile)
- core: `impl<T> Case<T>` and methods that only exist when `T: Display`.
- stretch1: a supertrait, `trait Label: Display`, and the error when a type implements only half.
- stretch2: the orphan rule: `impl Display for Vec<Exhibit>` is refused, and a newtype is the way round (a callback to Kitchen scales).
- stretch3: a blanket impl, `impl<T: Display> Label for T`, and the conflict it causes with the hand-written impls.

**Sale day** (write)
- core: functions that take `impl Fn(u32) -> u32`; closures that capture by reference.
- stretch1: `FnMut`: a rule that keeps a running count.
- stretch2: `move` and `FnOnce`: a voucher that is used up.
- stretch3: returning closures with `impl Fn`: `percent_off(n)`, and `both(a, b)` that composes two rules.

**Race results** (refactor)
- core: `filter`, `map` and `collect` replace the push loops.
- stretch1: the consuming adapters: `sum`, `count`, `min_by_key`, `any`, `all`, `fold`.
- stretch2: `collect` into a `HashMap`, a `String`, and a `Result<Vec<_>, _>`.
- stretch3: laziness (a chain does nothing until consumed; `take` on an endless range) and the three ways to iterate a `Vec`: `&v`, `&mut v`, `v`.

Each Race results stage has a `source` check that forbids loops in that stage's file, and a clippy check.

**Playlist** (exists)
- Reviewed after the six are written, for repetition: by then the learner has met everything in its core and first two stretches. The review decides what its briefs can stop explaining, whether any stage should be harder, and whether its last stage carries associated types on its own.
- `order = 70`, prerequisites and topics updated.

## Source checks

Used only where one construct is the stage's teaching point, and stated in the brief:

| Challenge | Stage | Rule | Message |
|---|---|---|---|
| Hire shop | core | needs `impl Hire for Drill` in `src/lib.rs` | Implement Hire for Drill |
| Hire shop | stretch3 | needs `where` in `src/lib.rs` | Write the bounds in a where clause |
| Sale day | stretch3 | needs `move` in `src/lib.rs` | Use move in the closures you return |
| Race results | every stage | forbids `for`, `while` and `loop` in the stage's file | Use iterator methods, not for loops |
| Race results | stretch3 | forbids `clone`, `cloned`, `to_owned` and `to_string` in `src/stretch3.rs` | Move the names out, don't copy them |

## Other work

- A `title` and two `links` for all 25 Level 4 topics.
- `ready = true` for Level 4, and the README status (26 challenges across Levels 1 to 4).

## Carried over from Level 3

- Every hint 3 points at the place and the approach, without the code.
- A brief names the compiler errors the learner is bound to meet, and explains any that mention something they haven't been taught.
- Tests use only forms the learner has met by that point.
- Walkthrough claims are exact.

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all seven Level 4 challenges and no uncovered Level 4 topic.
- Level 4 opens in the app without `--all-levels`.

## Other shapes considered

- **Split Playlist into the introductions.** Rejected: it means rewriting a finished challenge, and the level would have no challenge that uses traits, closures and iterators together.
- **Leave Playlist first.** Rejected: it meets traits, conversions, closures and iterator chains in one sitting, which is too much for a first look at traits.

## As built

The challenges follow the stage lists above, with these differences.

- **Hire shop:** the core gives the `Hire` trait in the starter and has the learner write an `impl` block. `Ladder` has one with a `todo!` body, and `Drill` has none, so the learner writes it. The core's source check looks for `impl Hire for Drill`.
- **Sale day:** stretch2 is `FnOnce` only. `move`, and returning closures with `impl Fn`, are both in stretch3, which has the source check for `move`.
- **Museum labels:** in stretch3 the learner writes the blanket impl. It conflicts with the hand-written impls, so they go. `Notice` loses its custom label as a result, because stable Rust can't keep one beside a blanket impl.
- **Race results:** the source check forbids `while` and `loop` as well as `for`. Stretch3 also forbids `clone`, `cloned`, `to_owned` and `to_string`.
- **Playlist:** stretch1 gained an import function, `Playlist::import`, that reads a whole text file of tracks using the new `FromStr` impl.
- **Race results:** stretch1 teaches `find`; the walkthrough names `any`, `sum` and `count` too, but the tests don't require them.
- **Playlist:** gained the `associated-types` topic, and lost the `+ '_` from the signatures of `tracks` and `longer_than`.
