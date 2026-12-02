<!-- stage: core -->
Order matters when tidying. `cargo fmt` goes first because it is free: it never changes what code does, and afterwards every later diff shows only real changes. Next come the `dbg!` calls, used before they are deleted. With `--nocapture` the one in `lowest` prints a line per pass round the loop, such as `[src/lib.rs:12:9] low = 9999`, which tells you straight away that the function starts from a made-up number. `dbg!` takes any expression and gives its value back, which is why `return dbg!(total as f64 / count as f64);` worked at all, and why you keep the inside when you remove it. For values you want in a message of your own, `{:?}` in `println!` prints the same debug form and `{:#?}` spreads it over several lines.

Then clippy, a group at a time:

```rust
pub fn lowest(readings: &[i32]) -> i32 {
    let mut low = 9999;
    for &reading in readings {
        if reading < low {
            low = reading;
        }
    }
    low
}

pub fn mean(readings: &[i32]) -> f64 {
    if readings.is_empty() {
        return -9999.0;
    }
    let mut total = 0;
    let mut count = 0;
    for reading in readings {
        total += reading;
        count += 1;
    }
    total as f64 / count as f64
}

pub fn is_frost(reading: i32) -> bool {
    reading < 0
}

pub fn summary(readings: &[i32]) -> String {
    let low = to_degrees(lowest(readings));
    let high = to_degrees(highest(readings));
    let average = mean(readings) / 10.0;
    format!(
        "{} readings: low {:.1}C, high {:.1}C, mean {:.1}C, frosts {}",
        readings.len(),
        low,
        high,
        average,
        frost_count(readings)
    )
}
```

The lints fall into three families. Some are about saying things once: `reading < 0` is already a `bool`, so wrapping it in `if ... { return true; } else { return false; }` or comparing a `bool` with `== true` adds words and nothing else. Some are about the last expression being the value: no `return` on the final line, no `let gap = ...; gap`. And some are about borrowing only what you need. `&Vec<i32>` accepts a `Vec` and nothing else, where `&[i32]` accepts a `Vec`, an array or part of either, and costs the caller nothing. Looping with `for &reading in readings` instead of an index removes a bounds check on every pass and, more usefully, a chance to index the wrong thing.

The early `return -9999.0;` in `mean` stays: `needless_return` only objects to a `return` on the last line. The tempting shortcut is `#[allow(clippy::...)]` above each function. That passes the check and teaches nothing; save `allow` for the rare case where you can say why clippy is wrong.

<!-- stage: stretch1 -->
A magic number is a literal whose meaning lives in the author's head. `0.2` in `dry_days` is a decision somebody made about what counts as rain, and `10.0` appears in two functions that silently depend on each other. Naming them puts the decision in one place and makes the code read as what it means.

```rust
pub const FROST_POINT: i32 = 0;
pub const TENTHS_PER_DEGREE: f64 = 10.0;
pub const DRY_DAY_LIMIT_MM: f64 = 0.2;
pub const FULL_CIRCLE: u32 = 360;
pub static COMPASS_POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

pub fn is_frost(reading: i32) -> bool {
    reading < FROST_POINT
}

pub fn to_degrees(tenths: i32) -> f64 {
    tenths as f64 / TENTHS_PER_DEGREE
}

pub fn compass_point(degrees: u32) -> &'static str {
    let sector = FULL_CIRCLE / COMPASS_POINTS.len() as u32;
    // Adding half a sector first turns rounding down into rounding to nearest.
    let index = (degrees % FULL_CIRCLE + sector / 2) / sector;
    COMPASS_POINTS[index as usize % COMPASS_POINTS.len()]
}
```

`const` and `static` look alike and differ in one way that matters. A `const` has no home: the compiler copies its value into each place it is used, as if you had typed the literal. A `static` is a single value at a fixed address that lives for the whole program. For a number there is nothing to choose between them, so use `const`. For a table, `static` says what you mean: there is one table. That is also where the `'static` in `&'static str` comes from. It marks a reference to something that lives for the whole program, which every string literal does. Both kinds need an explicit type, because they are part of the crate's public face and shouldn't change type because someone edited a value.

The best part is in `compass_point`. The `45`, `22` and `8` were never independent facts: they are 360 divided by the number of points, half of that, and the number of points. Deriving them means a sixteen-point table would need no other change. Not every literal needs a name, though. The `0` that starts a counter and the `2` in "half a sector" are clearer as they are, and so is the `.1` in the format string.

One common mistake is a constant named after its value, like `const TEN: f64 = 10.0;`. That is still a magic number, only longer. Name what the value is for.

<!-- stage: stretch2 -->
`9999` was standing in for "bigger than any reading", and it is only true for some readings. Pressures in pascals are all above it, so `lowest` returned 9999, a value that was never in the data. A sentinel that is also a legal value is a bug waiting for the right input. The type already has an honest candidate: nothing is greater than `i32::MAX`, so every reading passes the `<` test or equals it, and either way the answer is right.

```rust
pub fn lowest(readings: &[i32]) -> i32 {
    let mut low = i32::MAX;
    for &reading in readings {
        if reading < low {
            low = reading;
        }
    }
    low
}

pub fn spread(readings: &[i32]) -> u32 {
    if readings.is_empty() {
        return 0;
    }
    highest(readings).abs_diff(lowest(readings))
}

pub fn mean(readings: &[i32]) -> f64 {
    if readings.is_empty() {
        return f64::NAN;
    }
    // An i64 can hold the sum of any slice of i32s that fits in memory.
    let mut total: i64 = 0;
    for &reading in readings {
        total += reading as i64;
    }
    total as f64 / readings.len() as f64
}

pub fn summary(readings: &[i32]) -> String {
    if readings.is_empty() {
        return String::from("no readings");
    }
    // ... the format! call as before
}
```

Using the true limits exposes the next problem, which is the useful kind of failure. For an empty slice `highest - lowest` is now `i32::MIN - i32::MAX`, and that overflows: a panic in a debug build, a silently wrong number in a release build. The same goes for real data at both extremes. The gap between two `i32`s can be as large as 4,294,967,295, which is exactly `u32::MAX`, so `abs_diff` returns a `u32` and can never overflow. `mean` has the matching problem in its total, and widening the total to `i64` fixes it. The separate `count` has gone too, since the slice already knows its length.

`f64::NAN` is the float's own "no answer". It has one sharp edge: NaN is not equal to anything, including itself, so `mean(&[]) == f64::NAN` is always false and you must ask `is_nan()`. Dividing `0.0` by `0.0` would produce NaN without the early return, but saying so explicitly is kinder to the next reader. NaN also spreads through arithmetic and prints as `NaN`, which is why `summary` checks for emptiness itself.

Returning `i32::MAX` for "no lowest reading" is still a sentinel, just the least bad one. Rust's real answer is `Option<i32>`, where `None` can't be mistaken for a reading. You'll rewrite functions like these that way soon.

<!-- stage: stretch3 -->
Rust has two kinds of comment with two audiences. `//` is for whoever edits the code next. `///` and `//!` are for whoever calls it: `cargo doc` turns them into the same kind of pages you read for the standard library, and editors show them when you hover over a name.

```rust
//! Summaries for a small weather station.
//!
//! Temperatures arrive as whole numbers of tenths of a degree Celsius, so
//! `215` means 21.5C. Rainfall is in millimetres and wind direction is in
//! degrees clockwise from north.
//!
//! ```
//! use l1_weather_station::{highest, lowest};
//!
//! let readings = [-15, 30, 85];
//! assert_eq!(lowest(&readings), -15);
//! assert_eq!(highest(&readings), 85);
//! ```

#![deny(clippy::dbg_macro)]
#![deny(missing_docs)]

/// Readings below this, in tenths of a degree, count as a frost.
pub const FROST_POINT: i32 = 0;

/// Returns the lowest reading.
///
/// An empty slice has no lowest reading, so the answer is [`i32::MAX`]: the
/// one value no real reading can be below.
///
/// ```
/// use l1_weather_station::lowest;
///
/// assert_eq!(lowest(&[30, -15, 85]), -15);
/// assert_eq!(lowest(&[]), i32::MAX);
/// ```
pub fn lowest(readings: &[i32]) -> i32 {
    // ...
}
```

`#![deny(missing_docs)]` turns "we should document that" into a compile error, and the list of errors is your worklist: five constants and ten functions. The `#!` form with the `!` applies to the whole crate, like the `dbg_macro` line above it.

The convention is a first line that is one complete sentence, because that line becomes the entry in the index page. After a blank `///` line comes whatever the signature can't tell you. `fn mean(readings: &[i32]) -> f64` doesn't say what unit comes back or what an empty slice gives, and those are exactly the questions a caller has. Square brackets around a name in backticks, as in ``[`i32::MAX`]``, make a link in the generated page.

Examples in docs are compiled and run by `cargo test`, so they can't quietly go out of date the way the old `// gets the lowest` above `highest` did. Each one is built as a separate little program that uses your crate from outside, which is why it needs the `use` line. Keep them short: one typical call and one edge case is plenty.

For the `//` comments that remain, the test is whether deleting the comment loses information. `// average` above `fn mean` loses nothing. The note in `compass_point` about adding half a sector explains a step nobody would guess, so it stays. Commented-out code goes without ceremony, because version control remembers it better than a comment does.
