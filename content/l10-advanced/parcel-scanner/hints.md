<!-- stage: core -->
A fuzz target has one job: get the bytes to the code under test in the form it takes, and stay out of the way. Think about which inputs that form can't hold, and what the target should do with them instead of falling over itself.

---

The parser takes `&str`, so `std::str::from_utf8` decides whether there's anything to parse. For the driver, `std::panic::catch_unwind` turns a panic into an `Err`, and `AssertUnwindSafe` is what lets a closure that calls `target` into it.

---

In `fuzz_one`, only the `Ok` case of `from_utf8` does anything; a match or an `if let` with no `else` is all it needs. In `first_crash`, the closure you hand `catch_unwind` calls `target` on one input, and the search ends at the first input whose call comes back as an `Err`: a `for` loop with an early return, or an iterator adaptor that stops at the first match.

<!-- stage: stretch1 -->
Before you look at the parser, make the input small. Every line you can delete and still see the panic is a line that has nothing to do with the bug.

---

The panic is about a byte index and a character boundary. A `&str` is UTF-8, where one character can take more than one byte, and slicing a `str` at a byte index that falls inside a character panics.

---

The one line left in your shrunk input reaches one small function in `src/lib.rs`, and that function measures the text in one unit and cuts it in another. Make it work only in units that can't fall inside a character, so that no cut can land in the middle of one, and then see what the other seeds' scans say.

<!-- stage: stretch2 -->
Five allocations a label, and a label has five text fields. Look for where each field's text is made.

---

`to_string()` copies a `&str` into a new `String`, and that's an allocation. The `value` each line gives is already a `&str` that points into `text`; a `Label<'a>` can hold it as it is.

---

Change the struct first and let the compiler lead you: `text_field` and the `tracking` arm in `parse_label` are where the copies are made, and `text_field`'s return type changes with them. The lifetime on `parse_label`'s result ties each field to the `text` it was given.

<!-- stage: stretch3 -->
A round trip has three steps, and the property is about the first label and the last one. Think about what to do at each step when something isn't `Ok`.

---

`let ... else` handles the inputs there's nothing to check for: not UTF-8, or not a label. After that, `assert_eq!` on two `Label`s compares every field, and a `match` on the second parse can panic with its own message for the `Err` case.

---

In `round_trip`, keep the printed text in a variable of its own, since the second label borrows from it, and put it in your panic messages. Once the tests' wrong printers and parsers are all caught, read the input `print_label_survives_the_round_trip` shows you, and compare the weight on it with the weight `print_label` writes.
