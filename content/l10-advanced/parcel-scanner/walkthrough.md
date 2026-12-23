<!-- stage: core -->
A fuzz target is small on purpose. Its job is to turn bytes into the input the code under test takes, call it, and throw the answer away:

```rust
use std::panic::{self, AssertUnwindSafe};

pub fn fuzz_one(data: &[u8], parse: impl Fn(&str)) {
    if let Ok(text) = std::str::from_utf8(data) {
        parse(text);
    }
}

pub fn first_crash(
    inputs: impl IntoIterator<Item = Vec<u8>>,
    target: impl Fn(&[u8]),
) -> Option<Vec<u8>> {
    inputs
        .into_iter()
        .find(|input| panic::catch_unwind(AssertUnwindSafe(|| target(input))).is_err())
}
```

Bytes that aren't UTF-8 can't be a label, so they stop at the target. Two near misses fail the tests: `from_utf8(data).unwrap()` makes the target panic on input the parser never saw, and `String::from_utf8_lossy` feeds the parser text that isn't what the scanner read.

The usual tool is [cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html), which needs a nightly compiler and a C++ compiler, so it isn't part of this challenge. `cargo install cargo-fuzz`, then `cargo fuzz init` in the crate makes a `fuzz/` directory: a `fuzz/Cargo.toml` that depends on `libfuzzer-sys` and on your crate, and a first target in `fuzz/fuzz_targets/fuzz_target_1.rs`. The same target there is:

```rust
#![no_main]

use l10_parcel_scanner::{fuzz_one, parse_label};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    fuzz_one(data, |text| {
        let _ = parse_label(text);
    });
});
```

`cargo +nightly fuzz run fuzz_target_1` runs it until something crashes, which stops the run, as `first_crash` does. What it has that our scan hasn't is guidance. [libFuzzer](https://llvm.org/docs/LibFuzzer.html) is "coverage-guided": the build is instrumented so it can see which code each input reached, and an input that reaches code no earlier input did is kept in a *corpus* and mutated further. Our generator is blind: the crash was the 31st input with one seed and over 2,500 with another, and a bug behind two unlikely changes at once it might never find.

LibFuzzer's documentation lists what a target must be: tolerant of any input, never calling `exit()`, "as deterministic as possible", fast, and ideally not changing global state. Ours is all of those.

<!-- stage: stretch1 -->
Shrinking the scan's input, line by line, ends at one line:

```rust
use l10_parcel_scanner::{parse_label, LabelError};

#[test]
fn a_tracking_number_starting_with_a_dash_is_refused_not_a_crash() {
    assert_eq!(
        parse_label("tracking: —L990291").err(),
        Some(LabelError::BadTracking)
    );
}
```

That's the whole bug: a tracking number with eight characters, the first of them three bytes long. `check_tracking` counted characters, then called `split_at(2)`, which takes a byte index and panics when it isn't on a character boundary. Counting in bytes instead, with `len() != 8`, is the fix that looks right and isn't: `"B£D5014"` is eight bytes with the `£` across index 2, and one of the other seeds finds exactly that. Working on bytes throughout leaves nothing to split:

```rust
fn check_tracking(tracking: &str) -> Result<(), LabelError> {
    let bytes = tracking.as_bytes();
    if bytes.len() == 8
        && bytes[..2].iter().all(u8::is_ascii_uppercase)
        && bytes[2..].iter().all(u8::is_ascii_digit)
    {
        Ok(())
    } else {
        Err(LabelError::BadTracking)
    }
}
```

A non-ASCII byte is never an ASCII capital or digit, so anything with a multi-byte character in it is refused. `tracking.get(..2)`, which gives `None` rather than panicking, would do as well.

Wrapping the parser in `catch_unwind` would make the scan quiet and fix nothing, which is why a test counts panics with a hook. It wouldn't survive a real fuzzer either: `libfuzzer-sys` installs a panic hook that aborts the process, so a panic is a crash even when something would have caught it.

cargo-fuzz writes each crashing input to `fuzz/artifacts/<target>/crash-<hash>`, and `cargo fuzz tmin <target> <file>` does the shrinking for you: it keeps cutting the input while the target still crashes. The regression test is still yours to write. The fuzzer found the bug once; the test makes sure nobody brings it back, and the regression check proves it would have caught it.

<!-- stage: stretch2 -->
The five allocations were five `to_string()` calls, one per text field, each copying a slice the parser already had. A `Label<'a>` keeps the slices:

```rust
pub struct Label<'a> {
    pub tracking: &'a str,
    pub name: &'a str,
    pub street: &'a str,
    pub town: &'a str,
    pub postcode: &'a str,
    pub weight_grams: u32,
}

fn text_field(value: &str, field: Field) -> Result<&str, LabelError> {
    if value.is_empty() {
        return Err(LabelError::Empty(field));
    }
    Ok(value)
}
```

In `parse_label`, the `tracking` arm fills its slot with `value` rather than `value.to_string()`, and the function's result becomes `Result<Label<'_>, LabelError>`. The solution makes no allocations at all, for good labels or bad: 0 against budgets of 100 and 770, where the starter made 500 and 2,586. The cost moves to the caller, who must keep the text alive for as long as the label, which is usually free: the scanner's buffer is there anyway.

An allocation count is a proxy. It's exact and the same on every run, which is why a test can set a budget on it, but it says nothing about time: an allocation is "moderately expensive", in the [Rust Performance Book](https://nnethercote.github.io/perf-book/heap-allocations.html)'s words, and a loop with none can still be slow. Counting every allocation is *instrumentation*, which sees every event and adds work at each one. For time you'd use a *sampling* profiler such as [samply](https://github.com/mstange/samply), which records each thread's stack at a regular interval. A profiler runs a program, and this crate is a library, so you'd profile an example or a bench binary that parses a few million labels: `cargo install --locked samply`, a `profiling` profile that inherits `release` and sets `debug = true`, `cargo build --profile profiling --example scan`, then `samply record ./target/profiling/examples/scan`, which opens the profile in the Firefox Profiler. [`cargo flamegraph`](https://github.com/flamegraph-rs/flamegraph) (perf on Linux, xctrace on macOS) draws samples as a flame graph, where a box's width is the time that function was on the stack; give release builds debug symbols with `debug = true` under `[profile.release]` or `CARGO_PROFILE_RELEASE_DEBUG=true`. For allocations in a real project, `dhat-rs` does what our counter does, with tests for heap usage.

<!-- stage: stretch3 -->
The property follows the three steps, and is quiet whenever there's nothing to check:

```rust
pub fn round_trip(
    data: &[u8],
    parse: impl Fn(&str) -> Result<Label<'_>, LabelError>,
    print: impl Fn(&Label<'_>) -> String,
) {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(label) = parse(text) else {
        return;
    };
    let printed = print(&label);
    match parse(&printed) {
        Ok(again) => assert_eq!(again, label, "printed as {printed:?}"),
        Err(error) => panic!("{printed:?} doesn't read back: {error:?}"),
    }
}
```

`again` borrows from `printed` and `label` from `text`, two different lifetimes, and `assert_eq!` still compares them: `&'a str` is covariant in `'a`, so both labels can be seen as `Label` of the shorter one.

What it found was `print_label` writing 24,038 grams as `24.38kg`: `weight_grams % 1000` is 38, and `{}` doesn't pad it. The parser, rightly, wants three decimals, so the label didn't read back. The fix is `{:03}`:

```rust
"weight: {}.{:03}kg\n"
```

No crash would ever show this. Every function did what it was written to do, and the bug only appears when one function's output becomes another's input. A round trip, print then parse, or encode then decode, is the most useful property there is for that, because it needs no second implementation to compare against: the code checks itself.

Two ways to get it wrong are both in the tests. Comparing the printed text with the input objects to good labels written in a different order or with extra spaces. Checking only that the printed label parses lets a printer that swaps two fields through. Under cargo-fuzz the property is a target like any other: `fuzz_target!(|data: &[u8]| round_trip(data, parse_label, print_label));`, and its first failed assertion is a crash.

The counter in `tests/counting/mod.rs` is sound for two reasons. Its count is a `thread_local!` with a `const` initialiser, holding a `Cell<usize>` that needs no drop, so it needs no setting up on first use and nothing run at thread exit: counting never calls back into the allocator it's part of. And nothing in it can panic, because an allocator that unwinds is undefined behaviour.

That's Level 10. This last challenge used most of it: `catch_unwind` and a panic hook from Smoke alarm, an `unsafe impl` with its `// SAFETY:` comments from Coat check, and a `for<'a>` bound from Seating plan, over a `Label<'a>` that borrows its text. The tools are what carry over: a fuzz target, a property, a regression test and a measurement each find what reading the code didn't.
