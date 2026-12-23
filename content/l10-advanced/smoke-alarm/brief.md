Hearthguard makes a ceiling-mounted smoke and carbon monoxide alarm, and this is the library inside it, at version 0.4.0. Other teams build on it: the alarm's own firmware, a hub that watches every alarm in a building, and an app. Over four stages you'll make the compiler warn those teams about the mistakes they could make, give the library an optional feature, build it differently for debugging and for testing, and have it write a crash report when something panics.

**The crate.** `src/reading.rs` has `Reading`, one frame from the sensor, and `src/alarm.rs` has `Alarm`, which decides from a reading whether to sound. Everything is brought out in `src/lib.rs` with `pub use`, and the tests import from the crate's root:

```rust
#[derive(Debug, Clone, Copy)]
pub struct Reading                              // private fields
impl Reading {
    pub fn from_frame(sensor: u16, sequence: u32, smoke: u16, carbon_monoxide: u16,
                      fahrenheit_tenths: i16, celsius_tenths: i16, humidity: u8, battery_mv: u16) -> Reading
    pub fn sensor(&self) -> u16
    pub fn sequence(&self) -> u32               // each frame is one more than the last
    pub fn smoke(&self) -> u16                  // 0 to 1000
    pub fn carbon_monoxide(&self) -> u16        // parts per million
    pub fn fahrenheit(&self) -> f32             // 986 tenths is 98.6
    pub fn humidity(&self) -> u8
    pub fn battery_mv(&self) -> u16
}

pub enum Alert { Quiet, Smoke, CarbonMonoxide, Heat }

#[derive(Debug, Clone)]
pub struct Alarm
impl Alarm {
    pub fn new() -> Alarm                       // smoke 300, carbon monoxide 50, heat 135 °F
    pub fn smoke_limit(self, limit: u16) -> Alarm
    pub fn carbon_monoxide_limit(self, ppm: u16) -> Alarm
    pub fn heat_limit_f(self, degrees: f32) -> Alarm
    pub fn check(&self, reading: &Reading) -> Alert   // smoke first, then carbon monoxide, then heat
    pub fn is_smoky(&self, reading: &Reading) -> bool // from version 0.1, before check
}
```

The sensor sends each temperature twice, in tenths of a degree Fahrenheit and in tenths of a degree Celsius, and so far nothing reads the Celsius one. `src/crash.rs` has a `CrashLog` and two placeholders for stretch 3. Each stage has a `clippy` check, which runs `cargo clippy --all-targets -- -D warnings`, so every warning is an error there.

<!-- stage: core -->
Some mistakes can't be tested for, because they're in other people's code: a caller who ignores the answer `check` gives, a team still calling `is_smoky`, a hub whose `match` on `Alert` will break the day the alarm learns to detect gas. Attributes let the library tell the compiler about each of these, so the compiler tells the caller. And the library's own `#[allow]`s are about to become `#[expect]`s.

**Attributes you've met in Level 8.** A quick reminder, on a kettle:

```rust
#[must_use = "a kettle that's switched on and forgotten boils dry"]
pub fn switch_on(&mut self) -> Boiling { ... }        // ignoring the answer is a warning

#[deprecated(since = "2.1.0", note = "use `switch_on`, which stops at the boil")]
pub fn heat(&mut self) { ... }                         // every call is a warning, with the note

#[non_exhaustive]
pub enum Setting { Green, White, Black }               // other crates must have a `_` arm
```

`#[must_use]` goes on a function or on a type; on a type, every function returning it is covered. `#[deprecated]` doesn't change what the function does: it carries on working, and each caller gets a warning. `#[non_exhaustive]` changes nothing inside the crate that defines it, only in the crates that use it.

**`#[allow]` and `#[expect]`.** Both silence a lint on the item they're on. `#[expect]` also says the lint is meant to fire there: if it ever stops firing, because the code changed, you get the warning "this lint expectation is unfulfilled", so a silenced lint can't outlive its reason. Both take a `reason`, which the compiler shows beside the lint's message:

```rust
#[expect(clippy::too_many_lines, reason = "one arm per kettle model, in the catalogue's order")]
fn descale_instructions(model: Model) -> &'static str { ... }
```

`src/lib.rs` starts with `#![warn(clippy::allow_attributes)]` and `#![warn(clippy::allow_attributes_without_reason)]`. Leave both in: the stage's tests check they're still there. `allow_attributes` only looks at an attribute on an item, not an inner `#![allow(...)]` at the top of a file, and lints can also be turned off in `Cargo.toml`'s lint tables or by flags in `.cargo/config.toml`, and configured in a `clippy.toml`, so a test also reads every file in `src/` and `Cargo.toml` and fails on any `allow(` or `"allow"` it finds, in comments too, and fails if there's a `clippy.toml`, `.clippy.toml` or `.cargo/config.toml`. Under the `clippy` check, the starter's two `#[allow]`s in `src/reading.rs` fail with "#[allow] attribute found", with "help: replace it with: `expect`", and "`allow` attribute without specifying a reason". The same lint catches an `#[expect]` with no reason: "`expect` attribute without specifying a reason". If you delete an `#[allow]` instead, the lint it was holding back comes out ("field `celsius_tenths` is never read").

Change the library:

- `Alarm::check` is `#[must_use]`, with a message saying why.
- `Alarm::is_smoky` is `#[deprecated]`, since 0.4.0, with a note pointing at `check`. It still answers as before.
- `Alert` is `#[non_exhaustive]`.
- The two `#[allow]`s in `src/reading.rs` become `#[expect]`s, each with a reason.

**The tests** check the first three as the compiler would see them from another crate, so the file doesn't build until all three are in. `tests/core.rs` starts with `#![deny(unfulfilled_lint_expectations, unreachable_patterns)]`. One test calls `check` and ignores the answer, under `#[expect(unused_must_use)]`, and one calls `is_smoky` under `#[expect(deprecated)]`: until the attribute is there, nothing fulfils the expectation, and the build stops with "this lint expectation is unfulfilled". A `match` on `Alert` has a `_` arm after all four variants, which stops the build with "unreachable pattern" until `Alert` is `#[non_exhaustive]`. Without that `_` arm, a non-exhaustive `Alert` would stop it with **E0004** "non-exhaustive patterns: `_` not covered": that's the error the hub team would meet. The `clippy` check pins the `#[expect]`s. What a note or a reason says is up to you: nothing checks the wording.

<!-- stage: stretch1 -->
Hearthguard sells the alarm in Europe too. Give the library an optional `celsius` feature that adds a Celsius API, and leave the library exactly as it was for everyone who doesn't ask for it.

**Features.** A feature is a name in `Cargo.toml`'s `[features]` table. A crate that depends on yours turns it on with `features = ["celsius"]`, and so does `cargo test --features celsius`. Code behind `#[cfg(feature = "...")]` is only compiled when the feature is on. Otherwise it's removed straight after it's parsed: it must still be valid syntax, but nothing in it is looked up or type-checked, and it isn't in the library. Here's a kettle with a Bluetooth extra:

```toml
[features]
bluetooth = []          # the empty list: it turns on no other features
```

```rust
impl Kettle {
    #[cfg(feature = "bluetooth")]
    pub fn pair(&mut self, phone: &Phone) { ... }
}
```

A feature named in `default = [...]` is on unless the user turns default features off, so leave `celsius` out of `default`. A feature should only ever add things: a crate built with it must still work for code written without it. Asking for a feature `Cargo.toml` doesn't declare stops with "the package 'l10-smoke-alarm' does not contain this feature: celsius". cargo tells rustc which feature names exist, so a misspelt name in a `cfg` is the warning "unexpected `cfg` condition value: `celcius`", which the `clippy` check fails on.

With `celsius` on, add:

```rust
impl Reading {
    pub fn celsius(&self) -> f32            // the sensor's own Celsius value: 370 tenths is 37.0
}
impl Alarm {
    pub fn heat_limit_c(self, degrees: f32) -> Alarm   // the same limit as degrees * 9 / 5 + 32 in Fahrenheit
}
```

Without it, neither exists.

The stage has two `test` checks. `tests/stretch1_celsius.rs` runs with `--features celsius`, and starts with `#![cfg(feature = "celsius")]`, so that it builds to an empty test file without it. `tests/stretch1.rs` runs without the feature, and checks that `celsius` is off by default and that `Reading` has no `celsius` method then. It does that with a trait of its own that gives `Reading` a stand-in `celsius` returning `NaN`: a type's own method always wins over a trait's, so the stand-in only answers when there's no `celsius` in the library. A second stand-in gives `Alarm` a `heat_limit_c` that changes nothing, and a test checks that a limit of 0 °C leaves the alarm quiet on a 70 °F frame, so it's only the stand-in that answers. Run the file as `cargo test --test stretch1`; with `--features celsius` its first test fails, as it should. If a method is there without the feature, the `clippy` check also fails on the test file, with "trait `NoCelsiusHere` is never used" or "trait `NoCelsiusLimitHere` is never used", because the library's own method has taken the stand-in's place.

Once `celsius` reads `celsius_tenths`, the `#[expect(dead_code)]` from the core no longer holds when the feature is on, and `cargo test --features celsius` warns "this lint expectation is unfulfilled". Leave that warning for now: it's where stretch 2 starts.

<!-- stage: stretch2 -->
One crate is now several builds: with the feature and without, debug and release, and the build `cargo test` makes of the library for its own unit tests. Make each one say what it is, add a check that only debug builds make, and fix the warning from stretch 1.

**`cfg!`, `#[cfg_attr]`, `#[cfg(test)]` and `debug_assertions`.** `cfg!(...)` takes the same conditions as `#[cfg(...)]` and is `true` or `false`; it removes nothing, so both sides of an `if cfg!(...)` must compile in every build. `#[cfg_attr(condition, attribute)]` applies the attribute only when the condition holds. `#[cfg(test)]` is on only when `cargo test` builds the library's own unit tests, so a `#[cfg(test)] mod tests` inside `src/` is left out of the library everyone else gets, and can test private functions. `debug_assertions` is on in a build without optimisations: `cargo build` and `cargo test`, but not `--release`. On the kettle:

```rust
pub fn label() -> &'static str {
    if cfg!(feature = "bluetooth") { "smart kettle" } else { "kettle" }
}

#[cfg_attr(not(feature = "bluetooth"), expect(dead_code, reason = "only pairing reads it"))]
pairing_code: u32,

#[cfg(debug_assertions)]
fn check_the_element(&self) { ... }     // only in debug builds; so is every call to it

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_private_helper_works() { ... }
}
```

Code behind a `cfg` that's off is parsed and then removed, before any name in it is looked up or any type checked, so a mistake there that isn't a syntax error doesn't show until that build is made. A field that only exists in debug builds builds fine with `cargo build`, and `cargo build --release` then stops with **E0609** "no field `last_sequence` on type `&Alarm`", or **E0560** "struct `Alarm` has no field named `last_sequence`", wherever it's used without the same `cfg`, and with **E0433** "cannot find type `Cell` in this scope" if the `use` for `Cell` has the `cfg` and a use of it doesn't. `cfg!` is the opposite: `if cfg!(feature = "celsius") { reading.celsius() }` stops every build without the feature with **E0599** "no method named `celsius` found", since `cfg!` leaves the code there.

Write:

```rust
pub fn build_info() -> String       // in src/lib.rs
```

It answers `smoke alarm 0.4.0, celsius off, sequence checks on`: the version from `Cargo.toml` (`env!("CARGO_PKG_VERSION")`), then `on` or `off` for the `celsius` feature, then `on` or `off` for `debug_assertions`.

- **Sequence checks.** In a debug build, `Alarm::check` panics with `reading 7 arrived after reading 9` when a reading's `sequence` is lower than the last one that alarm checked; the same number again is fine, since the sensor resends a frame it isn't sure arrived. Each alarm keeps its own last number, in a field that only exists in debug builds. `check` takes `&self`, so the field is a `Cell<Option<u32>>` (`std::cell::Cell`, from Band practice in Level 5, with `get` and `set` for a `Copy` value). A release build trusts the sensor, and has neither the field nor the check.
- **The warning from stretch 1.** Keep `celsius_tenths` in every build, so that `from_frame` stays as it is, and make its `#[expect(dead_code, ...)]` apply only without the feature, with `#[cfg_attr]`. A `source` check looks for `cfg_attr` and `not(feature` in `src/reading.rs`.
- **A unit test.** Move the sum that turns tenths into degrees into a private function in `src/reading.rs`, `fn tenths(value: i16) -> f32`, use it in `fahrenheit` and `celsius`, and test it in a `#[cfg(test)] mod tests` at the bottom of the file. A `unit` check runs `cargo test --lib` and needs at least one test there.

`tests/stretch2.rs` runs without the feature and `tests/stretch2_celsius.rs` with it, and each works out the answer `build_info` should give from `cfg!` in the test itself. The checks run debug builds only, so nothing checks that a release build leaves the sequence check out, or even builds. Try `cargo build --release` and `cargo test --release --test stretch2` yourself: the file has a test that only runs there. Try `cargo clippy --all-targets --features celsius -- -D warnings` as well, since the `clippy` check only lints the build without the feature.

<!-- stage: stretch3 -->
When the alarm's firmware panics, it restarts, and nobody knows why. Have it write a line to its crash log first, saying where the panic happened and what it said.

**Panic hooks.** When a thread panics, before it unwinds, Rust calls the process's panic hook. The default hook prints `thread 'main' (14870568) panicked at src/main.rs:4:5:` and the message, and a backtrace if `RUST_BACKTRACE=1` is set. The number in brackets is the thread's id, and it changes on every run. `std::panic::set_hook` replaces it with a closure of your own, and `std::panic::take_hook` takes the current hook out, leaving the default in its place, and hands it back:

```rust
use std::panic;

let before = panic::take_hook();      // Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static>
panic::set_hook(Box::new(|info| {
    eprintln!("the kettle stopped: {info}");
}));
// ... a panic now runs the closure ...
panic::set_hook(before);              // the old hook again
```

The closure gets a `&PanicHookInfo`, from `std::panic`. `info.location()` is an `Option<&Location>` (it's always `Some` today, but the docs keep the right to change that), and a `Location` has `file()` and `line()`. `info.payload_as_str()` is the message as an `Option<&str>`: `panic!` always gives a message, and only `std::panic::panic_any(value)`, which panics with any value at all, can give `None`. `std::panic::catch_unwind(work)` runs a closure and stops a panic in it from going any further: `Ok` with the closure's answer, or `Err` if it panicked, after the hook has run. Its closure must be `UnwindSafe`, which a closure that only captures shared references usually is. Its `Result` is `std::thread::Result<R>`.

**Backtraces.** `std::backtrace::Backtrace::capture()` records the stack, but only if `RUST_LIB_BACKTRACE`, or `RUST_BACKTRACE` when that isn't set, is set to anything but `0`, so `RUST_LIB_BACKTRACE=0` turns it off even with `RUST_BACKTRACE=1`. Otherwise it's quick and records nothing. Its `status()` says which happened: a `BacktraceStatus` of `Captured`, `Disabled` or `Unsupported`. `BacktraceStatus` is `#[non_exhaustive]`, like your `Alert`, so a `match` on it needs a `_` arm.

`CrashLog` is a handle: clones share one list of lines, `write(line)` adds one, and `lines()` gives them back. Replace the two placeholders in `src/crash.rs`:

```rust
pub fn crash_line(info: &PanicHookInfo<'_>) -> String
pub fn report_crashes<R>(log: &CrashLog, work: impl FnOnce() -> R + UnwindSafe) -> std::thread::Result<R>
```

- `crash_line` gives one line: `crashed at src/alarm.rs:42: reading 7 arrived after reading 9 (backtrace disabled)`. The file and line come from the location, or the place is `an unknown place` if there isn't one. The message is `no message` if the payload isn't a string. The last part is `captured`, `disabled` or `unsupported`, from a `Backtrace::capture()` made in `crash_line`, and `unknown` for any status added later. A `source` check looks for `Backtrace::capture` in `src/crash.rs`.
- `report_crashes` sets a hook that writes `crash_line` to `log` and then calls the hook that was there before, so the usual message still prints. It runs `work` with `catch_unwind`, puts the hook from before back, and returns what `catch_unwind` gave. The hook must own everything it uses, so it takes a clone of the log. The hook from before is wanted twice, by your hook and when it's put back, so share it: `Arc::from(boxed)` turns the `Box` that `take_hook` gives into an `Arc<dyn Fn(&PanicHookInfo<'_>) + Send + Sync>`, and a closure that calls it is a hook to `set_hook` again.

**Nothing in a hook may panic.** A panic inside the hook, while the process is already handling one, aborts it: "thread panicked while processing panic. aborting." That's why the starter's `crash_line` returns a wrong answer rather than calling `todo!()`. If you see that line, the runner says "The test run stopped before it finished: the test program crashed or was aborted, so some tests have no result.", names the tests that hadn't finished (often every one in the file, shown as not run), and shows your panic's message and line just above it. The panic is in your hook, or in `crash_line`, which one of the tests calls from a hook of its own. A panic in `report_crashes` itself, outside the hook (a `todo!()` while you write `crash_line` first, say), fails that test with "report_crashes panicked instead of returning" and its message. `CrashLog::write` never panics.

**The tests.** A process has one panic hook, shared by every thread, and the tests in a file run on threads of one process, so two tests that set a hook at the same time would see each other's panics. Every test in `tests/stretch3.rs` holds the same lock from its first line to its last. A test puts in a quiet hook of its own, which records each panic's message, for `report_crashes` to find and call, and afterwards puts back the hook that was there before the test, whatever yours did, so the test's own failure messages print as usual. Each panic is on a line of its own, below the call to `report_crashes`, so the line in the report has to come from the panic. The tests check the line, `crash_line` called from a hook the test sets itself, that the quiet hook saw the panic too, that it's the hook again once `report_crashes` returns, and that work which doesn't panic hands back its answer. They work out the backtrace part with a `Backtrace::capture()` of their own, so they pass whether or not `RUST_BACKTRACE` is set; nothing checks a backtrace's frames, which differ from one platform and build to another.
