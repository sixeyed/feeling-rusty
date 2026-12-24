<!-- stage: core -->
Before changing anything, see each defect for yourself: run the reviewer's command for comments 1 and 6, and for comment 8 write the test it asks for and watch it fail. For each one, ask what kind of wrong it is: the wrong answer, a crash, or the right answer by the wrong road.

---

`CliError`'s documentation, and `exit_code`, say which variant is for a mistake on the command line. Indexing a slice that may be empty is a job for `Option`, in any of its forms: `first`, `split_first`, or a variable that starts as `None`. For two days, look at what the loop compares with what at the moment one day's entries give way to the next day's, and at `Entry::date`.

---

In `hourline-cli`'s `args.rs`, the `--at-least` arm of `gaps_args` turns the duration's error into a `CliError`; make it do that the way the `--round` value's helper further down does. In `hourline-core`'s `sheet.rs`, `gaps` should begin having seen no entry at all rather than taking the first one, and an entry on a later date than the latest one starts a new day instead of being measured against the day before.

<!-- stage: stretch1 -->
For comment 4, look at what `Overlap` holds and how `overlaps` builds one. For comment 5, ask what `gaps` has to do before it can give out the first gap: is it the sorting, or the whole loop?

---

A struct that holds references needs a lifetime parameter, as `Overlap<'a>` has. An iterator built from adapters can carry something from one item to the next if a closure in it owns that something, which takes `move`; and an iterator over a `Vec` the function made has to own the `Vec`, not borrow it.

---

In `sheet.rs`, `Gap`'s two entry fields become references and its `impl` block takes the lifetime. The hard part of `gaps` is the state: the latest entry of the day so far has to survive from one call of the closure to the next, and has to be forgotten the moment an entry on a new date comes along, exactly where the loop forgets it now. Then follow the compiler to the callers: `gaps` in `hourline-cli`'s `commands.rs`, and the doc example and test helper in `sheet.rs`, which used to index or measure a `Vec`.

<!-- stage: stretch2 -->
Take the three open comments one at a time, and give each the same test before deciding: what does it change, what do the project's tests say once it's in, and what does the documentation of that code promise?

---

`cargo test --workspace --no-fail-fast` runs the crates' unit tests as well as the root's. For a comment about behaviour, the doc comment on the function and the README's paragraph on `gaps` say what it must keep doing; for a comment about tidiness or messages, ask what a user or a caller gains. A reason given in a comment is a claim like any other: look for a case where it might not hold.

---

The three are in `args.rs`'s `gaps_args`, `commands.rs`'s `gaps` with `LongDate`'s `Display` in `hourline-core`'s `date.rs`, and the end of the loop in `sheet.rs`'s `gaps`. Apply each, run every test, and read what fails, if anything. For the one you keep out, think about when the reviewer will next look at this code, and what they will know about your decision when they do.

<!-- stage: stretch3 -->
Write for someone who will never open the diff. What can they do now that they couldn't before, why did anyone want it, and how do you know it works?

---

CONTRIBUTING.md gives the headings. Issue #78, quoted at the top of `REVIEW.md`, says why in its reporter's words. The tests you wrote and the commands in CONTRIBUTING.md's CI list are how it was tested. For clippy, `useless_conversion` explains itself when you read the lint's page.

---

In `PR.md`: under *What changed*, what `hourline gaps` prints and what `--at-least` does, and the cases its documentation promises, with no file names; under *Why*, the problem the reporter of #78 described; under *How it was tested*, the commands you ran and what your tests cover; then the `Closes` line, with the issue's number from `REVIEW.md`. Clippy's complaint is in `gaps` in `hourline-cli`'s `commands.rs`. The two comments you kept from the last stage belong in `args.rs` and in `LongDate`'s `Display`.
