<!-- stage: core -->
`from_code` already had the right signature. Returning `Result` is a promise to the caller that failure will come back as a value, but the body broke the promise: `BY_CODE[code as usize]` panics for any index past the end of the array. Indexing with `[]` always works that way, on arrays, `Vec`s and slices alike. `get` asks the same question and answers with an `Option`, which `match` turns into the `Result` the signature promised:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Stop = 0,
    Shunt = 4,
    Caution = 1,
    DoubleCaution = 2,
    Clear = 3,
}

impl Signal {
    pub fn from_code(code: u8) -> Result<Signal, UnknownCode> {
        match BY_CODE.get(code as usize) {
            Some(signal) => Ok(*signal),
            None => Err(UnknownCode(code)),
        }
    }
}
```

`code as usize` is safe: every `u8` fits in a `usize`, so the cast only widens the number. `get` hands back a `&Signal`, and `*signal` copies the signal out, which works because `Signal` derives `Copy`.

Now the other direction. For an enum whose variants carry no data, `as u8` gives the variant's discriminant. If you don't write one, the first variant gets 0 and each one after gets one more than the variant before it, so the starter's Shunt was 1 and Clear was 4. Writing `= 4` pins a number to a variant, and the codes no longer depend on the order the variants happen to be listed in. Someone can reorder them, or add a new one in the middle, without changing what goes down the line. The compiler also refuses two variants with the same discriminant, so a copy-paste slip can't send one code for two signals.

The cast only goes one way: there is no `3u8 as Signal`, which is why `from_code` exists.

A shorter `from_code`, using `Option`'s methods: `BY_CODE.get(code as usize).copied().ok_or(UnknownCode(code))`. `copied` turns the `Option<&Signal>` into an `Option<Signal>`, and `ok_or` turns `None` into the error.

<!-- stage: stretch1 -->
The starter's `if let Ok(signal)` silently dropped every byte it couldn't decode. That is the opposite of panicking, and just as bad: the box gets a shorter list of signals than the line sent, and nobody can tell which one went missing. A function that returns `Result` should only return `Ok` when everything worked.

```rust
use crate::{Signal, UnknownCode};

pub fn decode(message: &[u8]) -> Result<Vec<Signal>, BadByte> {
    let mut signals = Vec::new();
    for (position, &byte) in message.iter().enumerate() {
        match Signal::from_code(byte) {
            Ok(signal) => signals.push(signal),
            Err(UnknownCode(code)) => return Err(BadByte { position, code }),
        }
    }
    Ok(signals)
}
```

`enumerate` pairs each byte with its position. The pattern `&byte` copies the `u8` out of the reference the loop gives you, so there's no `*byte` later. The `return` inside the loop is what makes it the *first* bad byte: the function ends there, and the rest of the message is never looked at. The `Err(UnknownCode(code))` pattern takes the tuple struct apart as it matches, so `code` is the byte inside the error. `BadByte { position, code }` is shorthand for `BadByte { position: position, code: code }`, available whenever a variable has the same name as the field.

This is adding *context* to an error. `UnknownCode` knows which byte was wrong, but only `decode` knows where it was, so `decode` builds a richer error on the way out. That's also why `?` couldn't be used directly: there's no automatic way to turn an `UnknownCode` into a `BadByte`.

With a closure you can convert the error and then use `?`, which is how it's often written:

```rust
let signal = Signal::from_code(byte).map_err(|UnknownCode(code)| BadByte { position, code })?;
signals.push(signal);
```

<!-- stage: stretch2 -->
The rule of thumb: a `Result` is for things that can go wrong while the program is correct, and a panic is for things that only go wrong when the program isn't. Bytes from the line can be anything, however good the code is, so `receive` returns errors. A panel with no signals, or a question about signal 9 on a four-signal panel, can only happen if the program that built and uses the panel is wrong, and returning an error there would ask every caller to handle a bug they can't fix at run time.

```rust
pub fn new(count: usize) -> Panel {
    assert!(count > 0, "a panel needs at least one signal");
    Panel {
        signals: vec![Signal::Stop; count],
    }
}

pub fn show(&self, number: usize) -> Signal {
    assert!(
        (1..=self.signals.len()).contains(&number),
        "there is no signal {number} on this panel"
    );
    self.signals[number - 1]
}

pub fn entry_signal(&self) -> Signal {
    *self
        .signals
        .first()
        .expect("Panel::new makes sure a panel has at least one signal")
}

pub fn receive(&mut self, number: u8, code: u8) -> Result<(), LineError> {
    if number == 0 || number as usize > self.signals.len() {
        return Err(LineError::NoSuchSignal(number));
    }
    let signal = match Signal::from_code(code) {
        Ok(signal) => signal,
        Err(_) => return Err(LineError::BadCode(code)),
    };
    self.signals[number as usize - 1] = signal;
    Ok(())
}
```

The starter's `show` did panic, but with "attempt to subtract with overflow" for signal 0 (in a debug build, which is what tests use) or "index out of bounds: the len is 4 but the index is 4" for signal 5. Both describe the code's insides. The `assert!` describes the caller's mistake, in the caller's numbering.

The `assert!` in `new` is what makes the `expect` in `entry_signal` true. That's the pattern: check the rule once, where the value is made, then rely on it, and let `expect`'s message name the check you're relying on. Unlike `debug_assert!`, `assert!` runs in release builds too.

In `receive`, `let ... else` fits the decoding step: `let Ok(signal) = Signal::from_code(code) else { return Err(LineError::BadCode(code)); };`

<!-- stage: stretch3 -->
The bug was in the table, not in any logic: the last entry of `BY_CODE` said `Clear` where it should have said `Shunt`. Every earlier stage's tests passed because none of them ever decoded code 4. The regression test is the report, written as code:

```rust
use l3_signal_box::Signal;

#[test]
fn code_4_decodes_to_shunt() {
    assert_eq!(Signal::from_code(4), Ok(Signal::Shunt));
}
```

Against the starter it fails with `left: Ok(Clear)`, `right: Ok(Shunt)`, which is the report's symptom. After the fix it passes, and it stays in the project so the bug can't quietly return. Writing the test before the fix matters: a test you've only ever seen pass might not be testing what you think.

The fix is one word in the table. The unit test goes further and checks the rule the table was meant to follow, so a slip in any entry fails it:

```rust
const BY_CODE: [Signal; 5] = [
    Signal::Stop,
    Signal::Caution,
    Signal::DoubleCaution,
    Signal::Clear,
    Signal::Shunt,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_signal_in_the_table_sits_at_its_own_code() {
        for (code, signal) in BY_CODE.iter().enumerate() {
            assert_eq!(*signal as usize, code);
        }
    }
}
```

This test needs `BY_CODE`, which is private, so it can only be a unit test. That's the split in general: integration tests in `tests/` use the library the way a caller would, through `pub` items only, and unit tests in `src/` check the inside. Since the core stage the codes exist twice, as discriminants and as table positions, and the test ties the two together. You could also drop the table and write `from_code` as a `match` with one arm per code; with only five codes that's a fine design too.

When a test panics, the test harness catches it and marks that test failed, and the other tests still run. That's why `assert_eq!` works by panicking, and why `#[should_panic]` can turn the rule around.
