You have offered to help out on `sepval`, a small dependency-free library for reading and writing CSV-style text, and the maintainers have pointed you at issue #87. The whole repository is in your workspace: read `ISSUE.md` for the bug report and its follow-up comment, `README.md` for what the library does and how the source is laid out, and `CONTRIBUTING.md` for what the maintainers expect from a pull request. Nobody is going to tell you where the bug is. That part is the job.

<!-- stage: core -->
Find out why the reporter's valid row is being rejected, and fix it.

There are no new functions to write and no signatures to match. The acceptance tests in `tests/core.rs` use only the existing public API (`sepval::Reader::new` and friends) and check that:

- the row from the issue parses to its four fields, whatever comes before it in the input;
- a large export full of doubled quotes parses from start to finish;
- doubled quotes parse wherever they sit in a field, and from a source that delivers its data a few bytes at a time;
- input that really is malformed (`"closed"oops`, or a quote that is never closed) is still rejected, with the same error and line number as before.

The project's existing tests (`cargo test`) all pass today and must still pass when you are done.

A workable order of attack: reproduce the failure in a test of your own first, make it as small as you can, and only then read the code for the cause. Take the reporter's observations seriously, especially the odd ones. Each of them rules something out.

Keep the fix small and put it where the problem really is. `CONTRIBUTING.md` has a line about that.

<!-- stage: stretch1 -->
The fix is in, but nothing in the project's own test suite would have caught the bug, so nothing stops it coming back. `CONTRIBUTING.md` rule 1: every fix comes with a test.

Create `tests/regression.rs` with at least one `#[test]` that:

- **fails on the original code and passes on yours.** This is checked for real: your file is run against the pristine source, where it must fail, and against your fixed source, where it must pass;
- uses the public API, the way a user of the library would (`sepval::...`);
- is small and deterministic. A few lines of input chosen to hit the bug every time, not a generated three-megabyte file that happens to. Have a look at what constructors `Reader` offers;
- is named for the behaviour it protects, not for the issue number.

Check it the way the checker will: temporarily undo your fix, run `cargo test --test regression` and watch it fail, then restore the fix and watch it pass. A regression test you have never seen fail hasn't proved anything.

<!-- stage: stretch2 -->
Now the follow-up comment in `ISSUE.md`: with `Dialect::new().trim(true)`, the reporter's padded export comes back with the padding still attached to the first column of some rows, but not all of them.

This one reproduces every time from the sample in the comment. Work out what the affected rows have in common, find the cause, and fix it.

The tests in `tests/stretch2.rs` check that:

- the padded export from the comment is trimmed on every row;
- the first field of a row is trimmed whatever the previous row looked like, including with CRLF line endings and single-column input;
- quoted fields still keep their padding, and nothing is trimmed when `trim` is off.

Add a test for this fix to `tests/regression.rs` too. It must also fail on the original code.

<!-- stage: stretch3 -->
The code is fixed. Now make the pull request one the maintainers can merge without asking for changes. Work through the checklist in `CONTRIBUTING.md`:

- **Changelog.** Add entries to `CHANGELOG.md` under `## [Unreleased]`, beneath a `### Fixed` heading: one bullet for the doubled-quote fix and one for the trim fix. Write them for users of the library: what they would have seen, and when. The tests look for the word "quote" in one bullet and "trim" in another. Leave the released sections and the version number in `Cargo.toml` alone.
- **Clippy.** `cargo clippy --all-targets -- -D warnings` must be clean. It isn't at the moment, and not all of the warnings are in code you touched. Fix them properly; don't silence them with `#[allow]`. If a fix adds something to the public API, that deserves a changelog bullet too.
- **Formatting.** `cargo fmt --check` should pass.
- **No new dependencies.**

Everything from the earlier stages, and the project's own tests, must still pass.
