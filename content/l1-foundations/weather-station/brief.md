A hilltop weather station logs temperatures as whole numbers of tenths of a degree (so `215` means 21.5C), rainfall in millimetres and wind direction in degrees. Someone wrote a small library to summarise the logs. It works, and every test passes, but it was written in a hurry and it shows. You are not adding features here: you are turning working code into code you'd be happy to put your name on, with the standard tools doing most of the pointing.

<!-- stage: core -->
The tests in `tests/core.rs` already pass. This stage also has two checks that don't:

- **rustfmt**: `cargo fmt --check` must report nothing. Running `cargo fmt` rewrites the files for you.
- **clippy**: `cargo clippy --all-targets -- -D warnings` must be clean. Clippy explains each complaint and usually shows the replacement. Fix the code; don't silence the lint.

The code also has `dbg!` calls left in from a debugging session, and the `#![deny(clippy::dbg_macro)]` line at the top of `lib.rs` makes clippy reject them. Before you delete them, put them to work: run

```
cargo test --test core -- --nocapture
```

and read what they print. `dbg!` shows the file, the line, the expression and its value, which is a quick way to see what an unfamiliar loop is doing. Then take every one out. One of them is wrapped around a value the function still needs, so remove the macro and keep what's inside it.

Clippy will ask you to change the parameters that are `&Vec<...>`. When you are done, the public functions have exactly these signatures:

```rust
pub fn lowest(readings: &[i32]) -> i32
pub fn highest(readings: &[i32]) -> i32
pub fn spread(readings: &[i32]) -> i32
pub fn mean(readings: &[i32]) -> f64
pub fn is_frost(reading: i32) -> bool
pub fn frost_count(readings: &[i32]) -> usize
pub fn to_degrees(tenths: i32) -> f64
pub fn dry_days(rain_mm: &[f64]) -> usize
pub fn compass_point(degrees: u32) -> &'static str
pub fn summary(readings: &[i32]) -> String
```

What they return must not change:

```rust
lowest(&[-15, 30, 85])     // -15
mean(&[100, 105])          // 102.5
compass_point(350)         // "N"
summary(&[-15, 30, 85])    // "3 readings: low -1.5C, high 8.5C, mean 3.3C, frosts 1"
```

Leave the odd-looking `9999` and `-9999` alone for now. They get a stage of their own.

<!-- stage: stretch1 -->
The code is tidy, but it is full of numbers that mean something only to the person who typed them: `0`, `10.0`, `0.2`, `360`, `45`, `22`, `8`. Give them names. Add these public items to `lib.rs` and use them everywhere the bare number appears now:

```rust
pub const FROST_POINT: i32 = 0;            // readings below this are a frost
pub const TENTHS_PER_DEGREE: f64 = 10.0;
pub const DRY_DAY_LIMIT_MM: f64 = 0.2;     // less rain than this is a dry day
pub const FULL_CIRCLE: u32 = 360;
pub static COMPASS_POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
```

A `const` is a name for a value, and the compiler pastes the value in wherever the name is used. A `static` is one value stored at one fixed place for the whole run of the program, which suits a lookup table like the compass points. Both need their type written out, and both are named in `SCREAMING_SNAKE_CASE`.

`compass_point` should read from `COMPASS_POINTS` instead of building its own array, and its `45`, `22` and `8` should disappear too: all three can be worked out from `FULL_CIRCLE` and `COMPASS_POINTS.len()`.

No function changes what it returns. The tests use the new names, so they won't compile until all five items exist. rustfmt and clippy are checked again on this stage and on every stage after it.

<!-- stage: stretch2 -->
The station is getting two new sensors: a barometer that reports air pressure in pascals (around `101_325`) and a freezer probe that reports thousandths of a degree (around `-18_000`). Feed either to this library and it gives nonsense, because of the made-up numbers it uses to mean "nothing yet": `9999`, `-9999` and `-9999.0`. Replace them with the real limits of the types.

- `lowest` returns the right answer for any `i32`s, and `i32::MAX` for an empty slice. `highest` likewise, with `i32::MIN` for an empty slice.
- `spread` returns 0 for an empty slice. The gap between two `i32`s can be too big for an `i32`, so **change its return type**:

  ```rust
  pub fn spread(readings: &[i32]) -> u32
  ```

- `mean` returns `f64::NAN` ("not a number") for an empty slice. It must also survive readings whose total doesn't fit in an `i32`.
- `summary` returns `"no readings"` for an empty slice, instead of formatting three meaningless numbers.

```rust
lowest(&[101_325, 100_870])       // 100_870
lowest(&[])                       // i32::MAX
spread(&[i32::MIN, i32::MAX])     // 4_294_967_295, which is u32::MAX
mean(&[i32::MAX, i32::MAX])       // 2147483647.0
mean(&[]).is_nan()                // true
summary(&[])                      // "no readings"
```

When a test fails and you can't see why, a temporary `dbg!` on the running total or the running minimum will show you. Clippy will make sure it doesn't stay.

<!-- stage: stretch3 -->
The comments are the last mess: a TODO that is now done, a block of commented-out code, a note copied onto the wrong function, and nothing at all that a user of the library would see. Replace them with documentation.

- Add `#![deny(missing_docs)]` on its own line near the top of `lib.rs`. From then on the crate won't compile while any public item is undocumented, so the compiler gives you the to-do list.
- Start the file with `//!` comments describing the whole crate: what it is for and what units the readings are in. The very first line of the file must be a `//!` line, and the crate docs must include an example in a code block.
- Give every public function, `const` and `static` a `///` comment. Start with one sentence saying what it does, then add whatever a caller can't guess from the signature: units, and what happens with an empty slice.
- Put an example in a code block in the `///` docs of at least two items.
- Delete the TODO and the commented-out function. Where an ordinary `//` comment is still useful, it should say why the code is the way it is, not repeat what it does.

A code block in a doc comment is a test. This is one for `compass_point`:

```rust
/// Returns the compass point nearest to a wind direction in degrees.
///
/// ```
/// use l1_weather_station::compass_point;
///
/// assert_eq!(compass_point(90), "E");
/// ```
```

`cargo test --doc` runs only the examples, and plain `cargo test` runs them along with everything else. This stage runs them too, so an example that doesn't compile or gives the wrong answer fails the stage. `cargo doc --open` shows your docs as a web page, laid out the same way as the standard library's.
