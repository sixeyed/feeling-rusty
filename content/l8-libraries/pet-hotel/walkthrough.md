<!-- stage: core -->
The three crate-wide attributes become five entries, and the two scattered `#[allow]`s become one:

```toml
[lints.rust]
unsafe_code = "deny"
missing_docs = "warn"

[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
manual_range_contains = "allow"
```

```rust
//! Bookings for Tailwind Lodge, a hotel for dogs, cats and rabbits.
//! ...

use std::ffi::c_int;
use std::fmt;

// ... and further down, no attribute on nightly_rate or check_in

#[allow(unsafe_code)]
pub fn temperature_alarm(reading_c: i8, target_c: i8) -> bool {
```

Nothing the crate does changed, and that's the point of a refactor: the tests pass before and after. What changed is where the rules live and what they reach. Cargo turns each entry into a command-line flag for rustc and clippy, for every target in the package: that's why a finding's note can say "requested on the command line with `-D unsafe-code`". That's why the tests and the example each start with a `//!` line: the old `#![warn(missing_docs)]` only reached the library, and the table reaches them too.

The table is for rules about the whole package. An exception for one item still belongs on the item, so `temperature_alarm` keeps its attribute. An attribute in the source can override the table, because the attribute is nearer the code, unless the table says `forbid`. That's why `unsafe_code` is `deny` here. A crate with no unsafe code at all should say `forbid`, because then nobody can quietly add an `#[allow(unsafe_code)]` later; this crate calls C, and `forbid` would turn its one honest exception into E0453.

The order of levels matters less than it looks under the check. `-D warnings` turns warnings into errors, so `warn` and `deny` both fail the `clippy` check, but day to day `warn` lets `cargo test` run while you finish a change, and `deny` doesn't. Many projects keep lints at `warn` in `Cargo.toml` and add `-D warnings` in CI, which is what this check does.

`[lints]` arrived in Rust 1.74. A workspace can share one table between its member crates with `[workspace.lints]`, which a later challenge in this level uses.

<!-- stage: stretch1 -->
```toml
[lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
manual_range_contains = "allow"
pedantic = { level = "warn", priority = -1 }
must_use_candidate = "allow"
```

```rust
#[expect(
    clippy::struct_excessive_bools,
    reason = "the booking form asks four separate yes-or-no questions"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest { /* ... */ }

/// The price of a stay of `nights` nights for `guest`, in pence: the
/// [`nightly_rate`] for each night.
pub fn stay_cost(guest: &Guest, nights: u8) -> u32 {
    u32::from(nights) * nightly_rate(guest)
}

// in gen
    format!("{letter}{number:04}{initial}")

#[expect(unsafe_code, reason = "the heating code calls abs from the C library")]
pub fn temperature_alarm(reading_c: i8, target_c: i8) -> bool {
```

Cargo sorts the entries by priority and passes them to clippy in that order, lowest first, and a later flag wins over an earlier one for the same lint. `pedantic` at -1 goes first and switches on about a hundred and forty lints; `must_use_candidate` at 0 comes after and switches one of them off again. With both at 0 the order would be up to Cargo, which is why clippy refuses it.

`missing_errors_doc` and `missing_panics_doc` are in `pedantic`, so their own entries now repeat the group. They can stay as a record that the house cares about those two in particular, or go; nothing changes either way.

Three of the findings take a moment each. The doc link is better than backticks alone, since rustdoc turns it into a link. `u32::from` can't lose anything, which is what clippy is guarding: an `as` cast stays quiet if someone later makes `nights` a `u64`, while `From` stops compiling. The inlined format arguments are a matter of reading.

The fourth is where judgement comes in. Clippy's suggestion for many `bool`s, an enum or a state machine, suits flags that depend on each other. These are four separate answers on a form, so the exception is honest, and its reason tells the next reader why. Because it's an `#[expect]`, it will speak up if the struct ever loses a `bool`.

<!-- stage: stretch2 -->
```toml
unwrap_used = "warn"
dbg_macro = "warn"
print_stdout = "warn"
```

```rust
pub fn nightly_rate(guest: &Guest) -> u32 {
    match guest.species {
        Species::Dog => { /* ... */ }
        Species::Cat => 1900,
        Species::Rabbit => 1400,
    }
}

pub fn check_in(guest: &Guest, nights: u8, number: u32) -> Result<String, Refusal> {
    let Some(first) = guest.name.trim().chars().next() else {
        return Err(Refusal::NoName);
    };
    // ... the other three rules, unchanged, and no println!
    Ok(gen(guest.species, number, first))
}

fn gen(species: Species, number: u32, first: char) -> String {
    // ...
    let initial = first.to_ascii_uppercase();
    format!("{letter}{number:04}{initial}")
}
```

```rust
//! Run it with `cargo run --example front_desk`.

#![expect(
    clippy::print_stdout,
    reason = "an example shows what it did on the terminal"
)]
```

The `unwrap` was safe, but only because of a check two screens away. If someone moved the empty-name rule, or called `gen` from somewhere new, the safety would go and nothing would say so. With `let ... else`, the check and the letter are one statement: there's no letter without a name, and `gen` takes a `char` that can't be missing. `expect("name was checked")` would have quieted `unwrap_used` and kept the hidden dependency; that's why some crates add `expect_used` as well.

Each restriction lint is a decision about this crate. `print_stdout` fits a library and not a command-line program, which is why the example carries an exception; `unwrap_used` is common in libraries and would be tiresome in a quick script. Other restriction lints worth knowing: `allow_attributes_without_reason`, which makes every `allow` and `expect` give a reason; `undocumented_unsafe_blocks`, which wants a `// SAFETY:` comment on each `unsafe` block; and `todo`, which catches a `todo!()` before it ships.

`dbg!` prints to standard error, so `print_stdout` doesn't see it, and `eprintln!` has its own lint, `print_stderr`. Choosing lints one at a time means choosing which of these the house cares about.

<!-- stage: stretch3 -->
```toml
[package]
name = "l8-pet-hotel"
version = "0.1.0"
edition = "2024"
```

```rust
#[expect(
    unsafe_code,
    reason = "the heating code declares abs from the C library"
)]
unsafe extern "C" {
    fn abs(n: c_int) -> c_int;
}

// gen is now `reference`, at its definition and its call
fn reference(species: Species, number: u32, first: char) -> String {
```

```rust
fn main() {
    // Print a backtrace if anything below panics.
    // SAFETY: this is the first line of main, before any other thread has
    // started, so nothing else can be reading the environment.
    #[expect(
        unsafe_code,
        reason = "setting a variable is unsafe from the 2024 edition"
    )]
    unsafe {
        std::env::set_var("RUST_BACKTRACE", "1");
    }
```

Here is what `cargo fix --edition` did to this crate at the end of stretch 2, still on 2021. It changed `extern "C"` to `unsafe extern "C"`; renamed `gen` to `r#gen` at the definition and the call; and wrapped the example's call as `unsafe { std::env::set_var("RUST_BACKTRACE", "1") };`, above a comment, `// FIXME: Audit that the environment access only happens in single-threaded code.` (the Edition Guide shows it as `TODO`; Rust 1.100 writes `FIXME`). It touched none of the tests. It didn't change `edition` in `Cargo.toml`: that's yours, once the fixes are in.

What it left is the part that needs a person. Its output didn't pass clippy, on 2021 or 2024, because `unsafe_code = "deny"` reports any `unsafe extern` block, whichever edition wrote it, and the new `unsafe` block in the example; cargo fix knows the edition, not the house rules. Its `r#gen` works, but a new name reads better, and the function is private, so renaming costs nothing. And the `FIXME` is a question it can't answer: is the environment touched while other threads run? In this `main`, no. In a library function the honest answer is "I can't know", which is why a library should take values as arguments, as Level 7 did, rather than set the environment for itself.

Each fix also marks the code: the `unsafe extern` block says its signatures are a promise, as `unsafe` on the call says its arguments are. Since Rust 1.82 a block can mark a function `safe fn` so calls need no `unsafe`; that would be wrong for `abs`, which C leaves undefined for the most negative `int`.
