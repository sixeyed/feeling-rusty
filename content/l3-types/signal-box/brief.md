You're on shift in a signal box. The line sends each signal to the box as a one-byte code, and a small library decodes the codes and lights the panel. Right now one stray byte on the line crashes the whole box, which is the worst thing a signal box can do. Over four stages you'll turn bad input into errors the box can handle, decide which failures should still crash, and write your first tests. The tests are right; the code is wrong.

<!-- stage: core -->
`src/lib.rs` has the `Signal` enum, an error type and the decoder:

```rust
pub enum Signal { Stop, Shunt, Caution, DoubleCaution, Clear }

pub struct UnknownCode(pub u8);

impl Signal {
    pub fn from_code(code: u8) -> Result<Signal, UnknownCode>
}
```

The codes on the line are fixed: Stop is 0, Caution 1, DoubleCaution 2, Clear 3 and Shunt 4. Any other byte is not a signal.

```rust
Signal::from_code(2);     // Ok(Signal::DoubleCaution)
Signal::from_code(9);     // Err(UnknownCode(9))
Signal::Clear as u8;      // 3: the byte to send down the line
```

Run the tests. Two things are wrong.

**`from_code` panics on a bad byte.** Its signature promises a `Result`, but it looks the code up with `BY_CODE[code as usize]`, and indexing an array past its end panics: "index out of bounds: the len is 5 but the index is 9". A byte from the line can be anything, so a bad one is something the caller should be told about, not a crash. Make `from_code` return `Err(UnknownCode(code))` for a byte with no signal. An array has a `get` method, just like a `Vec`, that returns an `Option` instead of panicking. `get` lends you the item, so the compiler will say "expected `Signal`, found `&Signal`" until you copy the signal out with `*`.

**`as u8` gives the wrong codes.** `as u8` on an enum like this one gives the variant's *discriminant*, a number Rust stores for each variant. Unless you choose them, the discriminants count up from 0 in the order the variants are written. The variants are listed from most to least restrictive, so Shunt comes second and gets 1. Leave the order alone and give each variant its code explicitly, by writing `= 4` (and so on) after its name.

One test already passes. It checks the codes 0 to 3, and it should keep passing.

<!-- stage: stretch1 -->
Signals arrive in messages: a run of bytes, one code per signal. The decoder for a whole message is in `src/stretch1.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`, below the doc comment at the top:

```rust
pub mod stretch1;
```

```rust
pub struct BadByte {
    pub position: usize,
    pub code: u8,
}

pub fn decode(message: &[u8]) -> Result<Vec<Signal>, BadByte>
```

`decode` should return every signal in order, or, if any byte isn't a signal code, an error for the *first* bad byte that says where it was. Positions count from 0.

```rust
decode(&[3, 2, 1]);         // Ok(vec![Signal::Clear, Signal::DoubleCaution, Signal::Caution])
decode(&[0, 9, 1, 77]);     // Err(BadByte { position: 1, code: 9 })
```

The starter doesn't panic any more, but it goes wrong the other way: it skips any byte it can't decode and returns `Ok` with whatever was left. A message with a byte missing means a signal the box doesn't know about, and the person reading the panel would never find out. Errors you drop are as bad as panics.

The loop needs to know each byte's position, and it needs to stop at the first bad one. You won't be able to use `?` on the result of `from_code` here: its error is an `UnknownCode` and `decode` returns a `BadByte`, so the compiler would say "`?` couldn't convert the error to `BadByte`". Turn one into the other yourself.

<!-- stage: stretch2 -->
Add `pub mod stretch2;` to `lib.rs`. This module is the panel: one lamp for each signal the box controls, numbered from 1.

```rust
pub enum LineError {
    NoSuchSignal(u8),
    BadCode(u8),
}

impl Panel {
    pub fn new(count: usize) -> Panel
    pub fn show(&self, number: usize) -> Signal
    pub fn entry_signal(&self) -> Signal
    pub fn receive(&mut self, number: u8, code: u8) -> Result<(), LineError>
}
```

Not every failure should be a `Result`. Ask who made the mistake. Bytes from the line come from outside the program and can be wrong at any time, so those mistakes are errors the caller handles. But the panel's size and the signal numbers the program asks about are written into the program itself. If those are wrong, the program has a bug, and the honest thing is to stop with a message that says what broke. Make the panel behave like this:

- `Panel::new(0)` panics with the message `a panel needs at least one signal`.
- `show` with a number the panel doesn't have panics with `there is no signal 5 on this panel` (with the number asked for). Right now it panics with a message about indexes or subtraction, which describes the code, not the mistake.
- `entry_signal` returns a plain `Signal`. Because `new` makes sure a panel always has a signal 1, an `Option` here makes every caller handle a case that can't happen. Until you change its return type, `tests/stretch2.rs` won't compile: the compiler says "expected `Option<Signal>`, found `Signal`".
- `receive` with a signal number the panel doesn't have returns `Err(LineError::NoSuchSignal(number))` and changes nothing. It panics at the moment.

`assert!(condition, "message")` panics with the message when the condition is false, and the message can have `{}` placeholders like `println!`. On an `Option`, `expect("message")` gives you the value inside, or panics with your message if there isn't one; write the message to say why there always will be.

Some of the tests are marked `#[should_panic(expected = "...")]`. A test like that passes only if it panics, with a message that contains the text given.

<!-- stage: stretch3 -->
A bug report has come in from the box:

> **Shunt shows as Clear.** Tuesday 06:12. The yard sent code 4 to signal 2 to let a shunting engine into the siding. The panel lit Clear, which tells a driver the line ahead is open. Every other code shows correctly.

None of the earlier stages' tests ever decodes code 4, so none of them caught this. The first test in `tests/stretch3.rs` replays the report through the panel, and it fails until the bug is fixed. Your job is to write the tests that pin the bug down, and then fix it. There are two kinds of test in Rust, and you'll write one of each.

**An integration test** is a file in `tests/`. Each file is compiled as a separate program that uses your library from outside, so it can only reach `pub` items, through `use l3_signal_box::...`, like the test files you've been running. Create `tests/regression.rs`:

```rust
use l3_signal_box::Signal;

#[test]
fn a_name_that_says_what_should_happen() {
    // call the code, then check the result
}
```

Every function marked `#[test]` is a test. It passes if it returns, and fails if it panics. `assert_eq!(left, right)` panics, printing both values, if they're not equal; `assert!(condition)` panics if the condition is false.

This one is a *regression test*: it fails while the bug is there and passes once it's fixed, so the bug can't come back unnoticed. The stage checks exactly that, by running your `tests/regression.rs` against the original starter code, where it must fail, and against your code, where it must pass. So it can only use what the original code already had: `Signal`, its variants, `UnknownCode` and `Signal::from_code`. The stretch modules weren't declared there.

The original code has the core stage's bugs too, so make your test about the report: code 4 must decode to Shunt. If your core fix already put the table right, your new test will pass the first time you run it, and that's fine, because the check also runs it against the original code, where it must fail. Make sure it asserts something: a test with no assertion passes everywhere and proves nothing.

Write the test, run it and watch it fail. Then find the bug and fix it.

**A unit test** lives inside the code it tests. Add this at the bottom of `src/lib.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_says_what_should_happen() {
        // ...
    }
}
```

`#[cfg(test)]` means the module is compiled only when you run tests, and `use super::*;` brings in everything from the file above it, private items included. That's the difference that matters: a unit test can check private details that no integration test can see. Write at least one; this stage runs them with `cargo test --lib` and needs them all to pass. A good one checks the thing that went wrong here, in a way that would have caught it the day it was written.

The other tests in `tests/stretch3.rs` already pass. They pin down everything the report says still works, and they should still pass after your fix.
