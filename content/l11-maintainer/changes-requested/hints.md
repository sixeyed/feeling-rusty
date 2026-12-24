<!-- stage: core -->
Before changing anything, see each defect for yourself: run the reviewer's command for comments 1 and 4, and for comment 6 write the test it asks for and watch it fail. For each one, ask what kind of wrong it is: the wrong answer, a crash, or the right answer by the wrong road.

---

`CliError`'s documentation, and `exit_code`, say which variant is for a mistake on the command line. Indexing a slice that may be empty is a job for `Option`, in any of its forms: `first`, `split_first`, or a variable that starts as `None`. For two days, look at what the loop compares with what at the moment one day's entries give way to the next day's, and at `Entry::date`.

---

In `hourline-cli`'s `args.rs`, the `--at-least` arm of `gaps_args` turns the duration's error into a `CliError`; make it do that the way the `--round` value's helper further down does. In `hourline-core`'s `sheet.rs`, `gaps` should begin having seen no entry at all rather than taking the first one, and an entry on a later date than the latest one starts a new day instead of being measured against the day before.

<!-- stage: stretch1 -->
For comment 2, look at what `Overlap` holds and how `overlaps` builds one. For comment 3, ask what `gaps` has to do before it can give out the first gap: is it the sorting, or the whole loop?

---

A struct that holds references needs a lifetime parameter, as `Overlap<'a>` has. An iterator that keeps something from one item to the next can be `Iterator::filter_map` with a `move` closure that owns that something, over the sorted `Vec` turned into an iterator with `into_iter`.

---

In `sheet.rs`, `Gap`'s two entry fields become references and its `impl` block takes the lifetime. In `gaps`, keep the sort, and turn the loop into a single `filter_map` over the sorted entries whose closure owns the latest entry so far as an `Option` and gives back a gap only when there is one. Then follow the compiler to the callers: `gaps` in `hourline-cli`'s `commands.rs`, and the doc example and test helper in `sheet.rs`, which used to index or measure a `Vec`.

<!-- stage: stretch2 -->
Try the suggestion in your own copy, and run every test the project has, not only the stage's. What fails, and what is it about?

---

`cargo test --workspace --no-fail-fast` runs the members' unit tests too. Read `Timesheet::gaps`'s documentation and the README's paragraph about gaps, and ask whether "sorted by when they start" means "sorted by when they end".

---

The suggestion replaces the `if` at the end of the loop in `gaps`. With it applied, a unit test in `hourline-core`'s `sheet.rs` fails, and one bullet in `gaps`'s doc comment says why it should pass. Put the `if` back, then decide which of the three choices leaves the reviewer able to see what you saw.

<!-- stage: stretch3 -->
Write for someone who will never open the diff. What can they do now that they couldn't before, why did anyone want it, and how do you know it works?

---

CONTRIBUTING.md gives the headings. Issue #78, quoted at the top of `REVIEW.md`, says why in its reporter's words. The tests you wrote and the commands in CONTRIBUTING.md's CI list are how it was tested. For clippy, `useless_conversion` explains itself when you read the lint's page.

---

In `PR.md`: under *What changed*, what `hourline gaps` prints and what `--at-least` does, and the cases its documentation promises, with no file names; under *Why*, the problem the reporter of #78 described; under *How it was tested*, the commands you ran and what your tests cover; then the `Closes` line, with the issue's number from `REVIEW.md`. Clippy's complaint is in `gaps` in `hourline-cli`'s `commands.rs`.
