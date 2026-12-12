<!-- stage: core -->
Every `Err` that `import` and its helper return is a sentence with a few values in it. Which sentence is which kind of failure, and which of the values in it would a caller want back as values rather than words?

---

`#[derive(Debug, Error)]` from `thiserror`, with an `#[error("...")]` on each variant, gives you the type; `{line}` in a message reads the field called `line`. Change the error type in the signatures first, and the compiler lists every place that still makes a `String`.

---

The enum goes in `src/lib.rs` beside `Statement`. Then `import` and `parse_transaction` change their return types, and each sentence becomes its variant, with the values that were in it as fields. The one that needs a moment is the reader's error from `lines()`: `?` can't convert it yet, so it has to be turned into the `Io` variant on the way to the `?`.

<!-- stage: stretch1 -->
Two of the variants were caused by another error. Where did core put each of those errors, and can anything that only sees an `Error`, and calls `source()`, find them?

---

`#[source]` on a field makes it what `source()` returns. `#[from]` does the same and writes a `From` impl as well, so `?` converts; it only goes on a variant with no other fields to fill in.

---

The work is in the enum's declaration, on the field that holds each cause, or will: which of the two attributes a field can take depends on what else its variant holds. Then the place that builds the variant in `parse_transaction` has something to keep that core threw away.

<!-- stage: stretch2 -->
Each `map_err` in `run` makes a sentence from an error, and the error itself is dropped there. What would keep the starter's words and the original error, as two links in one chain?

---

`anyhow::Result<()>` as `run`'s return type, and the `Context` trait, whose `context` and `with_context` put a message on top of an error and keep the error behind it. The trait needs a `use` line.

---

Start with the `map_err` calls in `run`: the words each sentence has before its cause are the message to put on top of that error. When the tests pass, run the program by hand on `statements/broken.txt` and compare what `main` prints with what the starter printed.

<!-- stage: stretch3 -->
Look at every error `run` can return now. Which are about a statement the bank sent, which about reading or writing, and which about how the program was called? Which of those can be told apart by their type, and which only by being none of the others?

---

`bail!` and `ensure!` return an error made from a message. `downcast_ref` and `is` on an `anyhow::Error` see through its context to the error it was made from, but not into that error's own sources.

---

The two rules go in `run`, each at the first point where it can be known. In `exit_code`, the hard case is a read that failed, which arrives in two shapes: an `io::Error` with context on it, from opening a file or writing the summary, and an `ImportError::Io` with context on it, from `import`. Work out what `downcast_ref::<io::Error>()` gives for each before deciding what to ask.
