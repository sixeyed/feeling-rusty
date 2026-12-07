<!-- stage: core -->
Two separate problems. For the panic, follow `from_code(9)` into the array: how many entries does `BY_CODE` have, and what does `[]` do with an index past the end? For the codes, ask what number Rust gives each variant when nobody has said which number it should have.

---

`array[i]` panics when `i` is out of range; `array.get(i)` returns `Option<&T>` instead, `Some` with a reference to the item or `None`, and a `match` turns those two cases into `Ok` and `Err`. On an enum whose variants hold no data, you can set each discriminant by writing `Variant = number`, and `as u8` then gives exactly that number.

---

In `from_code`, the indexing line becomes a `match` on `BY_CODE.get(code as usize)`: the `Some` arm wraps the signal in `Ok`, putting `*` in front of it to copy it out of the reference, and the `None` arm builds `UnknownCode` from `code` and wraps that in `Err`. In the enum, add ` = ` and the code from the brief to each of the five variants without moving any of them. `BY_CODE` itself doesn't need to change for this stage.

<!-- stage: stretch1 -->
Follow `decode(&[0, 9, 1])` through the loop. What happens to the 9? And when the loop reaches it, does the code know it's at position 1?

---

`for (position, byte) in message.iter().enumerate()` gives you each item's position, counting from 0, along with a reference to the item, so keep the `*byte` the starter already passes to `from_code`. `return Err(...)` inside a loop ends the whole function there, so nothing after the first bad byte is looked at. A `match` arm can take apart the error as it matches: `Err(UnknownCode(code))` binds the byte inside it to `code`, as long as `UnknownCode` is imported.

---

Change the `for` line to the `enumerate` form from hint 2 and replace the `if let` with a `match` on `Signal::from_code`. The `Ok` arm pushes the signal as before; the `Err` arm returns early with a `BadByte` built from the loop's `position` and the code taken out of the error. Leave the `Ok(signals)` at the end alone: it's only reached when every byte decoded.

<!-- stage: stretch2 -->
Take the four bullet points in the brief one at a time and ask who is at fault each time: the line, or the program that's using the panel? Then look at what the starter does in each case.

---

`assert!(condition, "message {}", value)` panics with the formatted message when the condition is false, and does nothing otherwise. `option.expect("message")` returns the value inside a `Some` and panics with the message on `None`. `(1..=n).contains(&x)` asks whether `x` is between 1 and `n`. A test marked `#[should_panic(expected = "...")]` only needs the panic message to *contain* that text.

---

`new`: an `assert!` on `count` before the `Vec` is built. `show`: an `assert!` at the top that `number` is in the range from 1 to the number of signals, with `{number}` in the message; after it, the indexing line can't fail. `entry_signal`: change the return type, then call `expect` where `copied` is, with a message that says which code guarantees a signal 1, and copy the signal out with `*`. `receive`: before the line that changes the `Vec`, return `NoSuchSignal(number)` if `number` is 0 or bigger than the number of signals (compare it `as usize`).

<!-- stage: stretch3 -->
Start with the report, not the code. It says which byte came in and which signal should have come out. Write that down as one `assert_eq!`, run it, and look at what the failure prints as `left`. Then go looking for where `from_code` gets its answer.

---

An integration test only sees `pub` items, which is why the regression test has to go through `Signal::from_code`. A unit test inside `src/lib.rs`, in a `#[cfg(test)] mod tests` with `use super::*;`, can see private items too, including the `BY_CODE` table. A `for` loop with `assert_eq!` inside checks every case at once, and `iter().enumerate()` gives you each table entry with its position.

---

`tests/regression.rs`: a `use` line for `Signal` and one `#[test]` function that compares `Signal::from_code(4)` with `Ok` around the signal the report expected. The bug is a single wrong entry in `BY_CODE`. For the unit test, the table's rule is in its doc comment, "every signal, at the position of its code", and since the core stage `as` gives each signal's code: loop over the table and assert that each entry, cast `as usize`, equals its position.
