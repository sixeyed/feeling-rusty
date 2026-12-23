The water meter under the sink at Ivy Cottage takes a reading every hour, spots a tap left dripping overnight, and keeps a running total for the bill. Its library was written to be quick, with `unsafe` in four corners, and every test it came with passes. It's still wrong: each of those corners has undefined behaviour in it. Over four stages you'll find each one, remove it, and learn to let Miri find the ones no test can.

The crate uses the 2024 edition (`edition = "2024"` in `Cargo.toml`), unlike the challenges before it, because what that edition changed about `static mut` is part of stretch 2. `src/lib.rs` denies `clippy::undocumented_unsafe_blocks` and `clippy::missing_safety_doc`, as Coat check's did, so any `unsafe` block you write needs its `// SAFETY:` comment. Every module is already declared in `src/lib.rs`: the starter compiles, and you won't need to add anything there.

**Undefined behaviour.** Safe Rust can't do certain things: read past the end of an array, use memory after it's freed, have two threads write the same variable at once. `unsafe` lets you write code that could, and makes it your job that it doesn't. If it does, the program has *undefined behaviour* (UB), and that doesn't mean it crashes. It means the language says nothing at all about what happens. The compiler builds every program on the assumption that UB never happens, and optimises on that basis, so a program with UB may work, may give a wrong answer, may crash, and may do a different one of those after a compiler upgrade, a change of flags, or a change somewhere else entirely. A test that passes proves nothing about it. The Rust Reference's list, "Behavior considered undefined", is the place to look things up.

**What the runner checks.** Because a test can't see UB, each stage here has a check that can: a `source` check, a clippy check or a change of signature, which the stage's brief names. Each stage also has a **Tests under Miri** check.

**Miri** is an interpreter for Rust's intermediate code that checks, as each operation runs, whether it's allowed: every pointer read is in bounds, every value is initialised, no two threads race. When one isn't, it stops with a report saying what happened and where. It finds most UB on the paths your tests take, and for threads only in the interleavings it happens to try: it isn't a proof that there is none. It runs on a nightly toolchain. The runner uses the one pinned for this level, and when that isn't installed it marks the Miri check *skipped* and shows this command, which installs it alongside your normal toolchain without changing your default:

```text
rustup toolchain install nightly-2026-12-23 --profile minimal --component miri,rust-src
```

A skipped Miri check neither passes nor fails a stage: the stage's other checks decide. To run Miri yourself, put the toolchain's name after `cargo +` and add `miri` before `test`:

```text
cargo +nightly-2026-12-23 miri test --test core
```

Miri runs code far more slowly than a normal test run, so the files it runs are small. It stops at the first UB it finds, so the test with the UB fails and the rest show as not run. Each stage below shows the report Miri gives for the starter, so you can read it whether or not you've installed it; `...` marks where lines are cut.

<!-- stage: core -->
`src/day.rs` has a day of readings:

```rust
pub const HOURS: usize = 24;

pub struct Day                                   // private: the 24 readings, in a Vec<u32>
impl Day {
    pub fn new(litres: [u32; HOURS]) -> Day      // midnight to 1am first
    pub fn litres(&self, hour: usize) -> Option<u32>   // None for an hour past the end of the day
    pub fn night_flow(&self) -> u32              // smallest reading from midnight to 5am
    pub fn dripping(&self) -> bool               // night_flow above zero
}
```

Run the core tests with `cargo test --test core`. On every machine we tried, all four pass, including `an_hour_past_the_end_of_the_day_is_none`, which asks for hour 24. Now read `litres`. It reads first, through a raw pointer, and checks the hour afterwards, so for hour 24 it reads the four bytes after the end of the vector. The check then throws the value away, and the test gets the `None` it wanted. The test passed and the code has UB, which also means it needn't have passed: nothing promises what reading those bytes does.

Here's what Miri says about that test, whole but for the last line:

```text
error: Undefined Behavior: memory access failed: attempting to access 4 bytes, but got alloc46114+0x60 which is at or beyond the end of the allocation of size 96 bytes
  --> src/day.rs:27:32
   |
27 |         let reading = unsafe { self.litres.as_ptr().add(hour).read() };
   |                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Undefined Behavior occurred here
   |
   = help: this indicates a bug in the program: it performed an invalid operation, and caused Undefined Behavior
   = help: see https://doc.rust-lang.org/nightly/reference/behavior-considered-undefined.html for further information
help: alloc46114 was allocated here:
  --> src/day.rs:17:21
   |
17 |             litres: litres.to_vec(),
   |                     ^^^^^^^^^^^^^^^
   = note: this is on thread `an_hour_past_the_end_of_the_day_is_none`
   = note: stack backtrace:
           0: l10_leaky_tap::day::Day::litres
               at src/day.rs:27:32: 27:69
           1: an_hour_past_the_end_of_the_day_is_none
               at tests/core.rs:22:16: 22:30
           2: an_hour_past_the_end_of_the_day_is_none::{closure#0}
               at tests/core.rs:20:45: 20:45
...
```

Read it from the top. The first line says what went wrong: a 4-byte read at offset `0x60`, which is 96, in an allocation of 96 bytes, so just past its end. Then the line that did it, and the `help` line, which means what it says: the bug is in your program, not in Miri. Then where that memory came from, and which test was running. The backtrace is the call stack at that moment: frame 0 is where the UB happened, and each frame below it is what called the one above, down to the test. The `alloc` number changes from run to run. On Linux, Miri cuts thread names to 15 characters ("this is on thread `an_hour_past_th`"), so there the test's name is in the backtrace.

The check after the read looks like it saves the day. It doesn't, and not only in theory: the compiler may reason that since the read happened, and reading out of bounds is UB, which never happens, `hour` must have been in bounds, and so the check is always true and can go.

Fix `litres` so it never reads outside the day. The stage's checks:

- **Tests**: the four core tests, which pass on the starter.
- **Tests under Miri**: the same tests under Miri.
- **Read the day's hours with no unsafe in src/day.rs**: a `source` check. This read has no need of `unsafe`, so the fix is to take it out, and the check fails while the word `unsafe` is anywhere in the file's code. Comments don't count; text inside a string does.

<!-- stage: stretch1 -->
The meter sends its readings one at a time, and `src/fill.rs` collects them into a fixed-size array:

```rust
pub fn fill<T, const N: usize>(items: impl IntoIterator<Item = T>) -> Option<[T; N]>
pub fn day_from(readings: impl IntoIterator<Item = u32>) -> Option<Day>   // fill::<u32, HOURS>, then Day::new
```

`fill` takes the first `N` items, in order, and leaves any after them in the iterator (so `fill::<u32, 4>(&mut readings)` takes four and leaves the rest in `readings`). If the items run out first it returns `None`, and the items it had already taken are dropped.

**`MaybeUninit`.** `std::mem::MaybeUninit<T>` is space for a `T` that may not hold one yet. Making one with `MaybeUninit::uninit()` is safe; writing into it is safe; and `assume_init()`, which turns it into the `T`, is `unsafe`, because it's your promise that it really is initialised by then. A `MaybeUninit` never drops what's inside it, so anything you wrote and then gave up on is yours to drop. Here it is on a single value:

```rust
use std::mem::MaybeUninit;

let mut kettle = MaybeUninit::<Water>::uninit();
kettle.write(Water::boiled());                  // safe: write never reads the old contents
// SAFETY: the line above filled it.
let water = unsafe { kettle.assume_init() };    // only now is it Water
```

For an array, two shapes work on stable Rust 1.100. One is `MaybeUninit<[T; N]>`, whose `as_mut_ptr()` gives a `*mut [T; N]` that `.cast::<T>()` turns into a pointer to the first slot, for the `add` and `write` you met in Coat check. The other is an array of `MaybeUninit<T>`, written `[const { MaybeUninit::uninit() }; N]`, each slot with its own `write` and `assume_init_drop`; turning that into a `[T; N]` takes a pointer cast, because `MaybeUninit::array_assume_init` and `transpose` are still unstable on 1.100 (E0658 "use of unstable library feature `maybe_uninit_array_assume_init`"). For dropping several values in place, `std::ptr::drop_in_place` takes a `*mut [T]`, which `std::ptr::slice_from_raw_parts_mut(first, len)` makes.

The starter's `fill` gets this wrong twice. On the machines we tried, its tests show one:

```text
assertion `left == right` failed: the two items fill took should have been dropped when it gave up
  left: 3
 right: 1
```

The test hands it two clones of an `Rc`, so the count should be back to 1 once `fill` has given up. It's 3: the starter leaks them. (It reads 3 every time we ran it, but that run is of code with UB, so nothing promises it.) The other is the UB, and the tests can't see it. Miri can:

```text
error: Undefined Behavior: constructing invalid value of type [u32; 24]: at [0], encountered uninitialized memory, but expected an integer
  --> src/fill.rs:17:38
   |
17 |     let mut array: [T; N] = unsafe { MaybeUninit::uninit().assume_init() };
   |                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Undefined Behavior occurred here
   |
   = help: this indicates a bug in the program: it performed an invalid operation, and caused Undefined Behavior
...
   = note: this is on thread `a_day_needs_all_24_readings`
   = note: stack backtrace:
           0: l10_leaky_tap::fill::fill::<u32, 24, std::ops::Range<u32>>
               at src/fill.rs:17:38: 17:73
           1: l10_leaky_tap::fill::day_from::<std::ops::Range<u32>>
               at src/fill.rs:37:5: 37:33
           2: a_day_needs_all_24_readings
               at tests/stretch1.rs:54:15: 54:30
...
```

So can clippy: its `uninit_assumed_init` lint is an error by default, and says "this call for this type may be undefined behavior" at the same place. An uninitialised `u32` is UB even though every bit pattern is a valid `u32`: the `MaybeUninit` docs explain why.

Fix `fill`, keeping it an array filled one slot at a time. The stage's checks are its tests, Miri, clippy, and a `source` check, **Use MaybeUninit, with no uninit().assume_init(), zeroed().assume_init() or mem::zeroed**, which needs `MaybeUninit::` in `src/fill.rs` and fails while any of those three is there. (A `Vec` or an array of `Option`s would also work, but would skip what the stage is about.) One sound form is caught by it too: `let mut slots: [MaybeUninit<T>; N] = unsafe { MaybeUninit::uninit().assume_init() };` was the standard way to make an array of `MaybeUninit` before `[const { MaybeUninit::uninit() }; N]` existed, and it's fine, since a `MaybeUninit` may be uninitialised, but the check can't tell it from the starter's line. Use the `const` form.

Be clear what the checks can't see: without Miri, nothing here can tell whether your `assume_init` comes too early. Only Miri sees that.

<!-- stage: stretch2 -->
`src/usage.rs` keeps the running total for the bill, and the price list it's charged at, in two `static mut`s:

```rust
pub struct Tariff { pub pence_per_cubic_metre: u64, pub standing_charge_pence: u64 }

pub unsafe fn record(litres: u64)          // adds to the running total
pub unsafe fn total() -> u64               // the litres so far
pub unsafe fn tariff() -> &'static Tariff  // the price list, loaded on the first call
```

Each is an `unsafe fn` whose `# Safety` section says no other thread may be in the module at the same time. The app can't keep that promise: it reads each meter on a thread of its own, and two threads changing one variable at once without synchronisation is a *data race*, which is UB. Make all three safe to call from any thread. The stage's tests call them without `unsafe` from eight threads at once, so on the starter they don't build:

```text
error[E0133]: call to unsafe function `total` is unsafe and requires unsafe block
  --> tests/stretch2.rs:18:18
   |
18 |     let before = total();
   |                  ^^^^^^^ call to unsafe function
   |
   = note: consult the function's documentation for information on how to avoid undefined behavior
```

and the same for each call to `record`, `total` and `tariff`.

They check that no litre is lost when eight threads, started together at a `Barrier`, each record 100,000 times, that `tariff()` gives the price list, and that every thread gets the same one, loaded once. The total is one for the whole test binary, so each test takes a lock first, and no test sees another's litres.

**Why the 2024 edition minds.** Read `tariff`. It used to be `TARIFF.get_or_insert_with(Tariff::load)`, and in the 2024 edition that line is an error:

```text
error: creating a mutable reference to mutable static
  --> src/usage.rs:74:14
   |
74 |     unsafe { TARIFF.get_or_insert_with(Tariff::load) }
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable reference to mutable static
   |
   = note: mutable references to mutable statics are dangerous; it's undefined behavior if any other pointer to the static is used or if any other reference is created for the static while the mutable reference lives
...
   = note: `#[deny(static_mut_refs)]` (part of `#[deny(rust_2024_compatibility)]`) on by default
```

(Put back in place of line 74, it also warns that `tariff`, on line 71, is unused.)

The method call takes `&mut TARIFF` without your writing `&mut`. Someone silenced the error with `&raw mut`, which makes a raw pointer without a reference, and the reference is still made, one step later, where the lint can't see it.

Miri runs `tests/stretch2_miri.rs`, which calls `record` on two threads inside `unsafe` blocks so that it builds on the starter as well as on your safe version. Both threads wait at a `Barrier` first, so that they overlap; without it, Miri missed the race on a few of its seeds:

```text
error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-3` and (2) non-atomic read on thread `unnamed-2` at alloc43939
  --> src/usage.rs:48:14
   |
48 |     unsafe { TOTAL_LITRES += litres }
   |              ^^^^^^^^^^^^^^^^^^^^^^ (2) just happened here
   |
help: and (1) occurred earlier here
  --> src/usage.rs:48:14
...
   = help: this indicates a bug in the program: it performed an invalid operation, and caused Undefined Behavior
...
   = note: stack backtrace:
           0: l10_leaky_tap::usage::record
               at src/usage.rs:48:14: 48:36
           1: two_meters_record_at_once::{closure#0}::{closure#0}
               at tests/stretch2_miri.rs:25:30: 25:39
...
```

Which thread is `unnamed-2` and which `unnamed-3` can change between runs.

The fix isn't a better `unsafe` block: it's a `static` without `mut`, of a type that is safe to share. You met both of the types it needs in Toll booth, in Level 6: `std::sync::atomic::AtomicU64`, a `u64` that threads can change at once, and `std::sync::OnceLock<T>`, which holds a value set once, by whichever thread gets there first. Both work in a plain `static`, because their constructors are `const fn`s. `OnceLock`'s `get_or_init(f)` gives a `&T`, running `f` first only if it's still empty. A running total needs no stronger ordering than `Ordering::Relaxed`, since no other memory is published with it, though `SeqCst` is correct too. The `source` check, **Keep the total and the tariff with no static mut and no unsafe**, fails while `src/usage.rs` has either.

<!-- stage: stretch3 -->
`src/history.rs` keeps a long run of readings:

```rust
pub struct History                                   // private: the readings, in a Vec<u32>
impl History {
    pub fn new(litres: Vec<u32>) -> History          // oldest first
    pub fn litres(&self) -> &[u32]
    pub fn last_above(&self, litres: u32) -> Option<usize>   // position of the most recent reading above `litres`
    pub fn swap(&mut self, a: usize, b: usize)       // swaps two readings; panics if either is past the end
}
```

`swap` panics with "can't swap 1 and 3 in a history of 3 readings" (with the real numbers) when a position is past the end. Both methods walk the vector with raw pointers, both have a bug, and no ordinary test can catch either: the stage's seven tests pass on the starter on every machine we tried, and would most likely pass however many more you wrote, because neither bug changes a single value the program computes. They are only UB. This is the stage where Miri earns its keep, so read its two reports, which come one at a time since Miri stops at the first:

```text
error: Undefined Behavior: in-bounds pointer arithmetic failed: attempting to offset pointer by -4 bytes, but got alloc52423 which is at the beginning of the allocation
  --> src/history.rs:38:32
   |
38 |             reading = unsafe { reading.sub(1) };
   |                                ^^^^^^^^^^^^^^ Undefined Behavior occurred here
   |
...
   = note: this is on thread `nothing_above_the_level_is_none`
   = note: stack backtrace:
           0: l10_leaky_tap::history::History::last_above
               at src/history.rs:38:32: 38:46
           1: nothing_above_the_level_is_none
               at tests/stretch3.rs:18:16: 18:37
...
```

Nothing is read there. Look up what `add` and `sub` on a pointer require in their `# Safety` sections in the std docs: it isn't only reads that have to stay in bounds.

```text
error: Undefined Behavior: trying to retag from <137140> for Unique permission at alloc43758[0x4], but that tag does not exist in the borrow stack for this location
  --> src/history.rs:61:40
   |
61 |         let (first, second) = unsafe { (&mut *start.add(a), &mut *start.add(b)) };
   |                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |                                        |
   |                                        this error occurs as part of retag at alloc43758[0x4..0x8]
   |                                        while retagging field .0
   |
   = help: this indicates a potential bug in the program: it performed an invalid operation, but the Stacked Borrows rules it violated are still experimental
...
help: <137140> was created by a Unique retag at offsets [0x4..0x8]
  --> src/history.rs:61:41
...
help: <137140> was later invalidated at offsets [0x4..0x8] by a Unique retag
  --> src/history.rs:61:61
...
   = note: this is on thread `swapping_a_reading_with_itself_changes_nothing`
   = note: stack backtrace:
           0: l10_leaky_tap::history::History::swap
               at src/history.rs:61:40: 61:80
           1: swapping_a_reading_with_itself_changes_nothing
               at tests/stretch3.rs:36:5: 36:23
...
```

The second is about references, not memory. Miri tracks every reference by a *tag*, and the rules it checks them against are called Stacked Borrows. "Unique" is a `&mut`. Read the two `help` lines with tags in them as a story: a `&mut` was made at one place, then another `&mut` made at another place took its permission away, and then the first was used. The test in the backtrace tells you which values of `a` and `b` did it. The "potential bug ... still experimental" line is there because Rust's aliasing rules aren't final yet, but this code breaks the outline the Reference gives, and Miri's other model, Tree Borrows, reports it too.

Fix both, in safe code: slices already have methods that do each job without a raw pointer. The `source` check, **Fix the history in safe code, with no unsafe left in src/history.rs**, is the only check that can tell without Miri, and it fails while `unsafe` is anywhere in the file's code (comments aside; strings count).
