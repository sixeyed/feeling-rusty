Brearley Mill is a parcel sorting depot, and every parcel that comes off the van goes under a scanner that reads the text off its label. A small library turns that text into a `Label`. It passes every test anybody wrote for it, and the scanners still bring the belt to a stop now and then, the depot's servers are busier than they ought to be, and some reprinted stickers can't be read by the next scanner down the line. Nobody knows which labels do it. Over four stages you'll find out with tools rather than by reading the code: a fuzz target and a scan that finds the crash, a regression test that keeps it fixed, a counting allocator that measures the waste, and a second property that catches a bug no crash would show.

**The crate.** A library with no dependencies, edition 2021. A label is lines of `key: value`, in any order, and `src/lib.rs` has:

```rust
pub struct Label {                 // derives Debug, Clone, PartialEq, Eq
    pub tracking: String,          // two capital letters, six digits: "CR482130"
    pub name: String,
    pub street: String,
    pub town: String,
    pub postcode: String,
    pub weight_grams: u32,         // written on the label as kilograms: "1.250kg"
}

pub enum Field { Tracking, Name, Street, Town, Postcode, Weight }

pub enum LabelError {              // derives Debug, Clone, Copy, PartialEq, Eq
    NotAField,                     // a line that isn't `key: value` with one of the six keys
    Empty(Field),                  // nothing after the colon
    Repeated(Field),               // the same field twice
    Missing(Field),                // a field that isn't there
    BadTracking,
    BadWeight,                     // not kilograms with three decimal places
}

pub fn parse_label(text: &str) -> Result<Label, LabelError>
pub fn print_label(label: &Label) -> String     // writes a label in the form parse_label reads
```

Blank lines are skipped, and spaces around a key or a value don't count, so `  name :  Ada Lovelace  ` is the name `Ada Lovelace`.

**The test inputs.** `tests/common/mod.rs` has a small random generator, seeded with a number so that the same seed makes the same inputs on every machine, every time. `scanner_inputs(seed, count)` makes `count` inputs as `Vec<Vec<u8>>`: the first is a whole label, and the rest are labels with up to four random changes each (a character swapped for an accented letter, a symbol or a space, a character put in or taken out, a line dropped, repeated or swapped, the text cut short, or a byte set to anything at all, which can leave bytes that aren't UTF-8), with one in twenty only random bytes. `good_labels(seed, count)` makes whole labels with no changes. The stages use the seed `SEED` and scans of `SCAN` inputs, 1,000.

<!-- stage: core -->
**A fuzz target.** Fuzzing runs a piece of code on a great many inputs, most of them nonsense, and watches for it to fall over. The piece of code is the *fuzz target*: a function that takes bytes, returns nothing, and must never panic, whatever the bytes are. If it panics, the input it was given is a bug. A target hands the bytes to the code under test in whatever form that code takes, and throws the answer away: an `Err` from a parser is the parser doing its job, not a crash.

Write the target, in `src/lib.rs`:

```rust
pub fn fuzz_one(data: &[u8], parse: impl Fn(&str))
```

If `data` is UTF-8, `fuzz_one` hands it to `parse` as a `&str`, exactly as it is, the empty input included. If it isn't, there's nothing to parse, so `parse` isn't called. Either way, `fuzz_one` itself never panics, but a panic in `parse` must come out of it as it is: a target that caught it would hide the one thing a fuzzer is looking for, and a test checks that it doesn't. `std::str::from_utf8(data)` gives `Ok(&str)` or an `Err`. The tests pass in a closure that records what it's given, and to aim it at the depot's parser you pass `|text| { let _ = parse_label(text); }`.

**A loop that finds the crash.** Then the driver, which runs a target on each input in turn:

```rust
pub fn first_crash(
    inputs: impl IntoIterator<Item = Vec<u8>>,
    target: impl Fn(&[u8]),
) -> Option<Vec<u8>>
```

It returns the first input that `target` panics on, and stops there without running the rest; or `None` if `target` never panics. Smoke alarm caught a panic with `catch_unwind`. Here's one around a kettle:

```rust
use std::panic::{self, AssertUnwindSafe};

let outcome = panic::catch_unwind(AssertUnwindSafe(|| kettle.boil()));
if outcome.is_err() {
    println!("the kettle fell over");
}
```

Without `AssertUnwindSafe`, calling `target` inside `catch_unwind` fails to build with **E0277** "the type `impl Fn(&[u8])` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary". The compiler's help suggests adding `+ std::panic::RefUnwindSafe` to the signature: don't, because the tests' closures use a `Cell` and wouldn't be allowed in.

Each panic, caught or not, prints its message through the panic hook, which is why `first_crash` stops at the first: a scan that ran on would print one message per crash. The tests check that it stops, and they don't swap the hook in this stage.

Last, a test runs a scan of `scanner_inputs(SEED, SCAN)` through `fuzz_one` and `parse_label`, and checks that `first_crash` reports the first input that makes `parse_label` panic, by working that out the long way itself. The stage passes when your scan finds what's there. Stretch 1 shows you what it found.

<!-- stage: stretch1 -->
The stage's tests run your scan through `parse_label`, and the first fails with the input it found, written with `{:?}` so you can see every character:

```text
parse_label still panics on this input from the scan; shrink it, then fix the parser:
"tracking: —L990291\nnameé Zoë Brontë\n...
```

The panic itself, above that, comes from deep inside the standard library: `end byte index 2 is not a char boundary; it is inside '—' (bytes 0..3 of string)`.

**Shrink it by hand.** A fuzzer's input is rarely the bug's smallest form. Write a test with the whole input in `tests/regression.rs`, run it with `cargo test --test regression`, and take things away, a line at a time and then a character at a time, keeping each cut only if the test still panics, until nothing more can go. What's left tells you what the bug needs. When it's as small as it gets, make it the test: assert what `parse_label` should give for it, which is an `Err` saying what's wrong, not a panic.

This stage checks `tests/regression.rs` with a regression check: it's copied by itself onto the original starter code, where it must fail, and run against your code, where it must pass. So it can use only `parse_label`, `Label` and `LabelError` as the starter had them. The check can't tell a shrunk input from the whole one: shrinking is how you find out what to fix.

**Fix the parser.** Then fix `parse_label`, so that the scan finds no crash. A label that's wrong gives `Err`; nothing panics. Two things the tests look for:

- Scans with twenty other seeds find no crash either. A fix for only the input you shrank can leave its near neighbours.
- `parse_label` doesn't panic at all, even one it catches with its own `catch_unwind`. To see that, one test puts in a panic hook that counts every panic while it runs a scan. The process has one hook for all its threads, so every test in `tests/stretch1.rs` takes the same lock for its whole run, and the counting test puts the old hook back before asserting. When it fails, it says where the first panic happened and what it said.

Labels that read before your fix still read, and a label that was refused before is still refused, with the same `LabelError`.

<!-- stage: stretch2 -->
Now the servers. `tests/counting/mod.rs` has an allocator that counts: an `unsafe impl GlobalAlloc` that passes every request to the system's allocator and adds one to a count, with a `// SAFETY:` comment for each `unsafe` block, as in Coat check. `tests/stretch2.rs` installs it for its test binary with `#[global_allocator]`, and `allocations_in(|| ...)` gives the number of allocations, and reallocations, the closure made. The count is kept per thread, in a `thread_local!`, because the tests in a file run side by side and a count they all shared would add up each other's allocations. So it can't see allocations made on any other thread, and anything printed inside the closure would be counted too, which is why the tests don't print while measuring. What a measured closure returns goes through `std::hint::black_box`, so the optimiser can't drop allocations whose result nobody reads.

The budget is one allocation for each label read, and the starter is well over it:

```text
parse_label made 500 allocations reading 100 labels: the budget is 100
```

For these tests a count of allocations comes out the same on every run, on macOS and Linux, in debug and release builds; a time never would. Find where the five per label come from, and stop making them: the fields can be slices of the text the label was read from. Change `Label` to borrow its text:

```rust
pub struct Label<'a> {
    pub tracking: &'a str,
    pub name: &'a str,
    pub street: &'a str,
    pub town: &'a str,
    pub postcode: &'a str,
    pub weight_grams: u32,
}

pub fn parse_label(text: &str) -> Result<Label<'_>, LabelError>
pub fn print_label(label: &Label<'_>) -> String
```

A field that's `&str` with no lifetime fails with **E0106** "missing lifetime specifier"; the lifetime goes on the struct, `Label<'a>`, as in Level 5. One test checks that each field points into the scanned text rather than at a copy of it, and another that refused labels stay within the budget too. Every earlier stage's tests work with either form of `Label`.

<!-- stage: stretch3 -->
Last, the stickers that won't read back. A fuzz target can check a *property*, a rule that should hold for every input, by panicking when it doesn't, and then `first_crash` finds inputs that break the rule just as it found crashes. Write the round trip:

```rust
pub fn round_trip(
    data: &[u8],
    parse: impl Fn(&str) -> Result<Label<'_>, LabelError>,
    print: impl Fn(&Label<'_>) -> String,
)
```

If `data` is text and `parse` reads it as a label, then what `print` writes for that label must read back with `parse` as the same label. If it reads back as a different label, or doesn't read back at all, `round_trip` panics, with a message that says what was printed. Anything `parse` refuses in the first place isn't a label, so there's nothing to check.

The `'_` in `impl Fn(&str) -> Result<Label<'_>, LabelError>` is the lifetime of the `&str`, as in an ordinary function's signature: the bound means `for<'a> Fn(&'a str) -> Result<Label<'a>, LabelError>`, which you met in Seating plan. `parse_label` and `print_label` fit it as they are.

The tests run your `round_trip` with printers and parsers that are wrong on purpose (a printer that forgets the town, one that swaps two fields, a parser that adds a gram each time it reads), and expect `first_crash` to find an input it objects to for each; and with a printer that's right, over the same inputs, and expect no objection. Many of those inputs are good labels written differently from the way a printer writes them, with the lines in another order or extra spaces, so comparing text with text objects where it shouldn't.

Then the tests run `round_trip` with `parse_label` and `print_label`, and it objects. Fix what it finds.
