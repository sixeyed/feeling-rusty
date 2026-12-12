<!-- stage: core -->
Start with the report, not the code. The row is valid, and it parses alone, so the quote-handling logic is at least mostly right. The valuable clues are the strange ones: deleting rows *before* the failure moves it, deleting rows *after* changes nothing, and 0.3.4 was fine. The failure depends on the row's absolute position in the stream. The changelog for 0.4.0 says what changed: the reader now pulls its input through a fixed 8 KiB buffer.

That suggests an experiment. `Reader::with_capacity` sets the buffer size, so shrink it until a boundary lands inside a small input:

```rust
let text = "\"ab\"\"c\",d\n";
let reader = Reader::with_capacity(4, text.as_bytes(), Dialect::default());
// line 1: unexpected `"` after closing quote
```

Now the bug takes ten bytes instead of three megabytes, and you can read the code with a question in mind. The error comes from the `QuoteClosed` state in `reader.rs`, but that code is right: a quote after a closing quote *is* an error. The mistake is one step earlier, in how the `Quoted` state decided the first quote was a closing one. It asks `self.input.peek()`, and `peek` only looks at bytes already in the buffer. When the first quote of a pair is the last byte of a chunk, `peek` says `None`, meaning "end of input", when the truth is "not read yet".

```rust
// src/input.rs
/// Takes the next byte, or `None` at the end of the input.
pub(crate) fn next(&mut self) -> io::Result<Option<u8>> {
    let byte = self.peek()?;
    if byte.is_some() {
        self.pos += 1;
    }
    Ok(byte)
}

/// Looks at the next byte without taking it, or `None` at the end of the
/// input.
///
/// The next byte may not have been read from the source yet, so this
/// refills the buffer when everything in it has been consumed.
pub(crate) fn peek(&mut self) -> io::Result<Option<u8>> {
    if self.pos == self.len && !self.fill()? {
        return Ok(None);
    }
    Ok(Some(self.buffer[self.pos]))
}

// src/reader.rs, in the State::Quoted arm
if self.input.peek()? == Some(quote) {
```

Refilling inside `peek` is safe because it only happens when every buffered byte has been consumed, so nothing is overwritten. The signature change is the honest part of the fix: `&self` could never have refilled anything.

Tempting wrong fixes: accepting a quote in `QuoteClosed` at the symptom site without understanding why it got there; or enlarging the buffer, which only makes the failure rarer and does nothing for a socket that delivers a few bytes per read. A lookahead-free state machine, where `QuoteClosed` followed by a quote means "that was an escape, go back to `Quoted`", is a good alternative design and passes too, but it is a bigger change than this patch needs.

<!-- stage: stretch1 -->
A regression test has one job: fail if this bug ever returns. That means it must fail on the old code, deterministically, and for the right reason. A test that builds a huge file and hopes a boundary lands badly is slow and can stop covering the bug the day someone changes the default buffer size.

Knowing the cause lets you build the unlucky case on purpose:

```rust
// tests/regression.rs
use sepval::{Dialect, Reader};

fn rows(capacity: usize, text: &str, dialect: Dialect) -> Vec<Vec<String>> {
    Reader::with_capacity(capacity, text.as_bytes(), dialect)
        .map(|record| record.map(|record| record.into_fields()))
        .collect::<Result<_, _>>()
        .unwrap_or_else(|error| panic!("buffer of {capacity} bytes: {error}"))
}

#[test]
fn doubled_quote_split_across_a_buffer_boundary_is_one_literal_quote() {
    // A 4-byte buffer makes the first read `"ab"` and the second start with
    // `"c",`, so the two quotes of the pair arrive in different reads.
    let text = "\"ab\"\"c\",d\n";
    assert_eq!(&text[3..5], "\"\"", "the pair sits at bytes 3 and 4");
    assert_eq!(rows(4, text, Dialect::default()), [["ab\"c", "d"]]);
}

#[test]
fn doubled_quotes_parse_the_same_at_every_buffer_size() {
    let text = "id,note\n1,\"Leave at the \"\"back gate\"\", not reception\"\n2,\"\"\"\"\n";
    let expected = [
        vec!["id", "note"],
        vec!["1", "Leave at the \"back gate\", not reception"],
        vec!["2", "\""],
    ];
    for capacity in 1..=text.len() {
        assert_eq!(
            rows(capacity, text, Dialect::default()),
            expected,
            "buffer of {capacity} bytes"
        );
    }
}
```

The first test is the precise one: a comment and an assertion document exactly where the boundary falls, so a future reader can see what is being exercised. The second is the broad one. Sweeping every buffer size turns "the parse must not depend on chunking" into a property, and it would also catch a similar bug in any other lookahead added later.

Both go through the public API. A unit test on `Input::peek` is worth having as well (the solution adds one in `src/input.rs`), but it tests the mechanism. If someone later rewrites the buffering completely, only the public-API test still guards the user-visible behaviour.

Always watch a regression test fail. Revert the fix, run `cargo test --test regression`, see the reporter's exact error message, restore the fix. If it passes without the fix, it is testing something else.

<!-- stage: stretch2 -->
This report comes with a complete reproduction, so the work is in reading the pattern. Ids 2 and 3 keep their padding; 1 and 4 don't. The broken rows have nothing unusual in them. Look at what precedes each: rows 2 and 3 follow a row that ends with a quoted field, and row 4 follows one ending in a bare `none`. State is leaking from the end of one record into the start of the next.

The reader keeps a `field_quoted` flag so that `trim` leaves quoted fields alone. It is set when a field opens with a quote. Where is it cleared?

```rust
// before
fn next_field(&mut self) -> Result<State, Error> {
    self.end_field()?;
    self.field_quoted = false;
    Ok(State::FieldStart)
}

fn finish_record(&mut self) -> Result<Record, Error> {
    self.end_field()?;
    Ok(Record::new(std::mem::take(&mut self.fields)))
}
```

Only on the delimiter path. A quoted field that ends its line goes through `finish_record`, the flag stays `true`, and the first field of the next record is treated as quoted, so its trailing padding survives. The first delimiter then clears the flag, which is why only the first column is affected.

```rust
// after: src/reader.rs
/// Stores the bytes collected so far as a finished field and clears the
/// per-field state, whichever way the field ended.
fn end_field(&mut self) -> Result<(), Error> {
    let mut bytes = self.field.as_slice();
    if self.dialect.trim && !self.field_quoted {
        while let [rest @ .., b' ' | b'\t'] = bytes {
            bytes = rest;
        }
    }
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => return Err(self.syntax(SyntaxError::InvalidUtf8)),
    };
    self.fields.push(text);
    self.field.clear();
    self.field_quoted = false;
    Ok(())
}

fn next_field(&mut self) -> Result<State, Error> {
    self.end_field()?;
    Ok(State::FieldStart)
}

// tests/regression.rs
#[test]
fn first_field_is_trimmed_after_a_row_ending_in_a_quoted_field() {
    let text = "1  , \"likes tea\"\n2  , none\n";
    assert_eq!(
        rows(sepval::DEFAULT_CAPACITY, text, Dialect::new().trim(true)),
        [["1", "likes tea"], ["2", "none"]]
    );
}
```

Adding `self.field_quoted = false;` to `finish_record` also passes the tests, but it leaves two places that must each remember to reset. Moving the reset into `end_field`, next to `self.field.clear()`, puts all per-field cleanup in the one function every path goes through, so a third way of ending a field can't reintroduce the bug.

This is the same family as the first bug: state that outlived the thing it described. It deserves its own changelog line and its own regression test, because users would have seen it as a different problem.

<!-- stage: stretch3 -->
A fix that is correct but ignores the project's conventions costs a maintainer a review round. This stage is the part of the job that gets a pull request merged first time.

```markdown
## [Unreleased]

### Added

- `Record::is_empty`, to go with `Record::len`.

### Fixed

- A doubled quote (`""`) inside a quoted field is no longer rejected with "unexpected `"` after closing quote" when the two quote characters happen to fall either side of a read-buffer boundary. This affected large inputs and sources that deliver data in small pieces, and was introduced in 0.4.0 (#87).
- With `Dialect::trim` on, the first field of a row is now trimmed even when the previous row ended with a quoted field.
```

A changelog entry is for someone deciding whether to upgrade. It quotes the error message they would have searched for, says who was affected and since which version, and doesn't mention `Input::peek`. "Fixed bug in peek" is true and useless to them.

The three clippy findings:

```rust
// src/writer.rs: len_zero
if field.is_empty() {
    return false;
}

// src/input.rs: collapsible_if (already gone if you rewrote `next` on top of `peek`)
if self.pos == self.len && !self.fill()? {
    return Ok(None);
}

// src/record.rs: len_without_is_empty
/// Whether the row has no fields at all.
pub fn is_empty(&self) -> bool {
    self.fields.is_empty()
}
```

Two of these are in files the bug never touched. `CONTRIBUTING.md` says to fix them anyway, and that is a common policy: a tree that is always clean means any new warning is yours. `len_without_is_empty` is the interesting one, because the fix is a new public method. That is an API addition, so it gets a doc comment and an `### Added` bullet. Reaching for `#[allow(clippy::len_without_is_empty)]` would quieten the lint and leave users without the method the lint was right to ask for.

What you leave alone matters as much: no version bump (that happens at release), no edits to released sections, no new dependencies, no drive-by reformatting. Finish by running the three commands CI runs, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`, so that the first person to see a red build is you.
