<!-- stage: core -->
The same row parses when it is alone and fails when it is 5,311 rows into a file. Deleting rows before it moves the failure; deleting rows after it changes nothing. So the row's content isn't the whole story. What else is different about a row deep inside a big file, as far as the reader is concerned?

---

The changelog says 0.3.4 was fine and that 0.4.0 changed how `Reader` gets its data: in fixed-size chunks instead of all at once. The row fails only when it straddles the join between two chunks in a particular way. `Reader::with_capacity` lets you choose the chunk size, so you can put that join exactly where you want it in a ten-byte input. Then look at the one place where the parser has to know about the byte *after* the one it is handling.

---

In `src/reader.rs`, the `State::Quoted` arm decides between "doubled quote" and "closing quote" by calling `self.input.peek()`. Read `peek` in `src/input.rs` and ask what it returns when the buffer has been used up but the source still has data. Its doc comment promises `None` only at the end of the input. Make that true: let `peek` refill the buffer when it is empty (it will need `&mut self` and an `io::Result`), and update the call in the reader.

<!-- stage: stretch1 -->
The reporter needed a 3 MB file to see the failure because that is how far in the first unlucky row was. You know the cause now, so you can arrange the bad luck. What is the smallest input and setup that puts the two quotes of a `""` on opposite sides of a read?

---

`Reader::with_capacity(capacity, source, dialect)` is public and takes any `Read`, including `text.as_bytes()`. With a tiny capacity, a boundary falls every few bytes. Either pick one capacity and count bytes so the pair straddles it, or loop over every capacity from 1 to the length of the input and assert the same result each time.

---

Create `tests/regression.rs` with `use sepval::{Dialect, Reader};`. Write a test such as `doubled_quote_split_across_a_buffer_boundary_is_one_literal_quote`: take the text `"ab""c",d` plus a newline, read it with `Reader::with_capacity(4, text.as_bytes(), Dialect::default())`, collect the records and assert the first field is `ab"c`. With four-byte reads the first chunk is `"ab"` and the second starts with the other quote. Undo your fix to confirm the test fails, then put it back.

<!-- stage: stretch2 -->
Line up the rows whose id keeps its padding against the ones that don't. Don't look at the broken rows themselves; look at the row *above* each of them. What do the rows above the broken ones have that the others lack?

---

Rows 2 and 3 each follow a row that ends with a quoted field. Row 4 follows a row ending in a plain `none` and is fine. The reader has to remember "this field was quoted" so that `trim` leaves it alone. Something is carrying that memory from the last field of one record into the first field of the next.

---

In `src/reader.rs`, follow `field_quoted`. It is set in the `FieldStart` arm and read in `end_field`. Now find where it is cleared: only in `next_field`, which runs when a field ends at a delimiter. A field that ends at a line break goes through `finish_record` instead, and the flag is left set. Clear it in `end_field` itself, so every way of ending a field resets it, and drop the reset from `next_field`.

<!-- stage: stretch3 -->
Read your changelog entry as the reporter would. They don't know what `Input::peek` is. Would they recognise their own problem in your bullet, and know whether upgrading fixes it?

---

Keep a Changelog groups bullets under `### Added`, `### Changed` and `### Fixed` inside each version, with `## [Unreleased]` at the top. For clippy, run `cargo clippy --all-targets -- -D warnings` and read each lint's explanation; every one names the idiom it wants. There are three, in `src/input.rs`, `src/record.rs` and `src/writer.rs`.

---

Under `## [Unreleased]` add `### Fixed` with two bullets: one saying a doubled quote in a quoted field could be wrongly rejected with "unexpected `"` after closing quote" on large inputs or slow sources since 0.4.0, and one saying that with `trim` on the first field of a row was not trimmed when the previous row ended with a quoted field. For clippy: `field.len() == 0` becomes `field.is_empty()` in the writer; the nested `if` in `Input::next` collapses into one condition with `&&` (if your fix didn't already remove it); and `Record` has a public `len` so it wants a public `is_empty`, which goes under `### Added` in the changelog.
