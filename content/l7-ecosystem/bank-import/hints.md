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

The work is in the enum: `Io`'s field takes one attribute, and `BadAmount` gets a new field with the other. Then `parse_transaction`'s `map_err` keeps the error its closure is given, instead of dropping it, and what core wrote by hand to turn the reader's error into `Io` can go, since `?` does it now.

<!-- stage: stretch2 -->
Each `map_err` in `run` makes a sentence from an error, and the error itself is dropped there. What would keep the starter's words and the original error, as two links in one chain?

---

`anyhow::Result<()>` as `run`'s return type, and the `Context` trait, whose `context` and `with_context` put a message on top of an error and keep the error behind it. The trait needs a `use` line.

---

In `run`, each `map_err` becomes context, with the starter's words up to the point where the cause was glued on; the two that name a path need the closure form. In `src/main.rs`, the `eprintln!` needs the format that prints the whole chain.

<!-- stage: stretch3 -->
Look at every error `run` can return now. Which are about a statement the bank sent, which about reading or writing, and which about how the program was called? Which of those can be told apart by their type, and which only by being none of the others?

---

`bail!` and `ensure!` return an error made from a message. `downcast_ref` and `is` on an `anyhow::Error` see through its context to the error it was made from, but not into that error's own sources.

---

In `run`, the usage rule belongs before any file is opened, and the account rule where each statement has just been imported. In `exit_code`, the hard case is a read that failed, which can arrive as an `io::Error` on its own or as one variant of `ImportError`: ask about the library's error first, and decide its code with a `match` on the variant.
