# Plan: finish Level 5, "Lifetimes and smart pointers"

Status: built.

## Goal

Level 5 has one challenge (Highlighter) and 21 planned topics, 13 of them with no challenge. Highlighter meets lifetimes, structs that borrow, `Cow`, `Rc` and `RefCell` for the first time, all in one sitting. This plan adds seven challenges that each introduce part of the level, and keeps Highlighter as the capstone, reviewed for repetition once the others are written, as Playlist was in Level 4.

It keeps the shape of Levels 2 to 4: one core plus three stretches, 30 to 50 minutes, std only.

## Not in this plan

- Levels 6 to 9. Threads, `Arc` and `Mutex` are Level 6: this level's shared ownership is single-threaded (`Rc`, `RefCell`, `Cell`), and the walkthroughs say where the thread-safe versions come.
- `unsafe`, raw pointers and `Pin` (Level 8).
- A release.

## The challenges

| Order | Id | Kind | Topics | Idea |
|---|---|---|---|---|
| 10 | `l5-phrase-book` | fix-compile | lifetimes, lifetime elision | A phrase book's lookup functions hand back borrowed words, and the compiler wants to know whose. |
| 20 | `l5-timetable` | write | structs with references, zero-copy, `Cow` | Parse a train timetable into records that borrow from the text, copying only when a name has to change. |
| 30 | `l5-spam-filter` | extend | trait objects, dyn compatibility, returning closures | A mail filter knows two kinds of rule, held in an enum. Users now want to add their own. |
| 40 | `l5-pocket-calculator` | fix-compile | `Box`, unsized types, `Deref` | A calculator's expression tree is a type that contains itself, and the compiler says it has infinite size. |
| 50 | `l5-settings-loader` | refactor | `Box<dyn Error>`, downcasting | A settings loader has an error enum with a `From` impl for everything. Swap it for boxed errors, and find out what that costs. |
| 60 | `l5-band-practice` | fix-bug | `Rc`, `RefCell`, `Cell`, interior mutability | Every member of a band gets a copy of the set list, so nobody sees anyone else's changes. |
| 70 | `l5-ticket-barrier` | write | `mem::take`/`replace`/`swap`, `Drop` and RAII, typestate, `PhantomData` | A station barrier that can't be opened twice, because the type won't let you. |
| 80 | `l5-highlighter` | write | (exists) | The capstone: lifetimes, `Cow`, and shared state in one program. |

Prerequisites chain in order: each challenge lists the one before it, and Phrase book lists `l4-playlist`.

This is the first level below 7 with an `extend` challenge: a small multi-module crate the learner adds a feature to. The design always had the mix moving that way.

### Stages

**Phrase book** (fix-compile)
- core: one borrowed input, one borrowed output: where elision does the work, and what the rule is.
- stretch1: two borrowed inputs: E0106 "missing lifetime specifier", and writing `<'a>` to say which input the result comes from.
- stretch2: a result tied to one input and not the other; the caller-side error (E0597, "does not live long enough") when a signature claims too much.
- stretch3: what a lifetime can't fix: returning a reference to a local (E0515), and choosing to return an owned value.

**Timetable** (write)
- core: `Departure<'a>` holding `&'a str` fields, built by splitting one line of text.
- stretch1: `impl<'a>` methods: the difference between returning `&'a str` and returning something tied to `&self`.
- stretch2: a whole timetable: `Vec<Departure<'a>>` from the text with no `String` allocated, shown by a test that the slices point into the original.
- stretch3: `Cow<'a, str>`: tidy a station name only when it needs tidying, and borrow it otherwise.

**Spam filter** (extend)
- core: add a third rule to the existing enum, to feel what "closed" means: every `match` in the crate has to change.
- stretch1: a `Rule` trait and `Vec<Box<dyn Rule>>`: mixed types in one collection, which Hire shop said had to wait.
- stretch2: dyn compatibility: a trait with a generic method or one that returns `Self` can't be made into an object (E0038), and `where Self: Sized` is the way through.
- stretch3: rules that are just closures: `Box<dyn Fn(&Message) -> bool>`, stored and returned, which Sale day said had to wait.

**Pocket calculator** (fix-compile)
- core: `enum Expr { Number(i64), Add(Box<Expr>, Box<Expr>), ... }`: E0072, and why a `Box` fixes it.
- stretch1: building and evaluating trees: moving out of a `Box`, `*boxed`, matching through it.
- stretch2: unsized types: why `str`, `[T]` and `dyn Trait` only appear behind a pointer; `Box<str>` and `Box<[i64]>`; `?Sized`.
- stretch3: `Deref`: a wrapper that behaves like what it wraps, and the deref coercion that has been turning `&String` into `&str` since Level 2.

**Settings loader** (refactor)
- core: replace the error enum and its `From` impls with `Box<dyn Error>`, so `?` takes anything.
- stretch1: an error type of your own that fits: `impl Error`, `Display`, and `source()`.
- stretch2: getting the type back: `downcast_ref` to treat one kind of failure differently.
- stretch3: the trade: write down, in code, which functions keep a precise error type and which box. The public API returns the enum; the internals box.

**Band practice** (fix-bug)
- core: the set list is cloned per member; share it with `Rc` and see `Rc::strong_count`.
- stretch1: sharing something you need to change: `Rc<RefCell<...>>`, `borrow` and `borrow_mut`.
- stretch2: the panic `RefCell` gives where the compiler would have given an error: a `borrow_mut` held across a call that borrows again. Find it and shorten the borrow.
- stretch3: `Cell` for a counter, and a method that takes `&self` yet counts its calls.

**Ticket barrier** (write)
- core: `mem::take`, `mem::replace` and `mem::swap`: moving a value out from behind `&mut`.
- stretch1: `Drop`: a guard that closes the barrier when it goes out of scope, however the function ends.
- stretch2: typestate: `Barrier<Closed>` and `Barrier<Open>`, with `open` only on one and `close` only on the other, so the wrong call doesn't compile.
- stretch3: `PhantomData`: why the state parameter needs it, and that it takes no space.

**Highlighter** (exists)
- Reviewed after the seven are written, for repetition: what its briefs can stop explaining, whether any stage should be harder, and whether its hints meet the standard.
- `order = 80`, prerequisites and topics updated.

## Checks beyond tests

Only where one construct is the stage's teaching point and tests can't pin it, each stated in the brief. As built:

| Challenge | Stage | Check | Rule | Message |
|---|---|---|---|---|
| Timetable | core | source | needs `struct Timetable<'` | Declare Timetable with a lifetime parameter |
| Settings loader | core | source | forbids `enum` in `src/lib.rs` | Replace the error enum with Box<dyn Error> |
| Band practice | stretch3 | source | needs `Cell<u32>` | Make looks a Cell<u32> |
| Ticket barrier | core | source | needs `mem::` | Move the value out with std::mem |
| Ticket barrier | stretch2 | doctest | a `compile_fail` doc test must exist and pass | (none) |
| Ticket barrier | stretch3 | source | needs `PhantomData` | Mark the state with PhantomData |

Pocket calculator has none. Phrase book, Spam filter and Highlighter have none either. Most stages in this level are pinned by types in the tests' signatures.

## Authoring guide first

Level 4's most common review finding was a third hint that gave the answer. Before the challenges are written, `docs/authoring.md` gets the standard the Level 4 review settled on, with an example of a hint 3 that passes and one that doesn't, plus the other lessons from Levels 3 and 4:

- A brief shows a skeleton for each first-of-its-kind construct.
- A brief names the compiler errors the learner is bound to meet.
- A `source` check goes only where the construct is the teaching point.
- A write challenge's core has the learner write real code.

## Other work

- A `title` and two `links` for all 21 Level 5 topics.
- `ready = true` for Level 5, and the README status (34 challenges across Levels 1 to 5).

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all eight Level 5 challenges and no uncovered Level 5 topic.
- Level 5 opens in the app without `--all-levels`.

## Other shapes considered

- **Six new challenges, with `Box` and trait objects in one.** Rejected: recursive types, unsized types, `Deref`, trait objects and dyn compatibility are five ideas, and each needs a stage.
- **Split Highlighter into the introductions.** Rejected for the same reason as Playlist: the level would lose the one challenge where borrowing, `Cow` and shared state meet.
- **Lifetimes last.** Rejected: structs that borrow, `Cow` and trait objects all carry lifetimes in their types, so the learner needs to read them first.

## As built

Where the challenges differ from the stage lists above.

- Phrase book's core is the case where the answer always comes from one input. Stretch1 is the case where it can come from either.
- Timetable's core has the learner declare a struct with a lifetime, checked by name.
- Timetable's planned `Cow` source check was dropped because the tests already pin both variants.
- Spam filter's enum is called `BuiltIn` from the start, and stays for the built-in rules.
- Pocket calculator pins "moved, not copied" with an address test, not a source check.
- Settings loader's core forbids the enum in `lib.rs`. The public enum of stretch3 lives in `stretch3.rs`.
- Band practice checks for `Cell<u32>` by name, since a `RefCell<u32>` passes the tests.
- Ticket barrier's last stage is `PhantomData` with state markers that can't be constructed. Sealing the states with a trait was dropped to keep the challenge within 50 minutes. Its typestate stage has a `compile_fail` doc test.
- Highlighter's core gained `find_first`, a function with two lifetimes that matter separately.
- The authoring guide was updated first. One Level 4 hint (Paint mixer's) and one Spam filter sentence were corrected on this branch.
