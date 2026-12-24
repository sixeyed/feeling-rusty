Two days ago you opened pull request #140 on `hourline`, the plain-text timesheet tool: a new command, `hourline gaps`, for issue #78. This morning tbirchwood, one of the maintainers, reviewed it and requested changes. Your workspace is the repository with your branch checked out, so your change is in it exactly as you submitted it. `REVIEW.md` holds what the tracker shows: the issue, the reviewer's summary, and eight comments, each on a line of your diff with the code it's about. `README.md` and `CONTRIBUTING.md` are the project's own. A review isn't a to-do list to work down from the top. Each comment asks for something different, a fix, a different design or an answer, and working out which is the job.

<!-- stage: core -->
Comments 1, 6 and 8 point at plain defects. Reproduce each one, then fix it. Leave the other five for now; later stages come back to them.

**Start where the reviewer was.** Each comment names a file and a line and quotes the code, so go there first, then read the whole function around it: the quoted lines are where the reviewer noticed something, not always where the fix goes. Where the reviewer ran the command, run it too. `cargo run -q -p hourline-cli --` builds the `hourline` command and runs it with whatever follows the `--`, and `-` as the timesheet reads standard input, so you can feed it a few lines with `printf`:

```
$ cargo run -q -p hourline-cli -- total samples/november.hours
46h 45m
$ printf '2026-11-02\n09:00-10:00 internal\n' | cargo run -q -p hourline-cli -- check -
standard input: 1 entry on 1 day, 1h 00m in all
```

**What each one needs.**

- **Comment 1** is about which `CliError` variant a bad `--at-least` becomes. Read `CliError`'s documentation in `crates/hourline-cli/src/error.rs`, including `exit_code`, and see how `report` handles a bad `--round`.
- **Comment 6** is a panic. The fix is whatever gives the answer the reviewer says is right, not a different panic or an error.
- **Comment 8** asks for a test, and suspects a bug. Add the test to `tests/gaps.rs`, next to the others, and drive the command through the file's `hourline` helper, as they do. Run it, see what it shows, then fix what it finds. The function's documentation says what should happen.

**What's checked.**

- `tests/core.rs` runs the command and `Timesheet::gaps`: a bad `--at-least` is a mistake on the command line, with exit code 2 and the duration's own message; a timesheet with no clock times, or none at all, has no gaps and doesn't panic; the night between two days isn't a gap, and gaps are found day by day; and the README's example prints what the README says.
- **Your test is checked for real.** `tests/gaps.rs` is run against the code as you submitted it, where at least one of its tests must fail, and against your code, where all of them must pass. It is built against the code as it was, too, so use only what existed then: the command, through the helper, rather than the library's types, which later stages change. That check can't tell which case your test is about, so `tests/core.rs` also looks for a test in `tests/gaps.rs` with at least two different dates in it (outside `//` comments). Write the test comment 8 asks for.

**Not checked: the project's own tests.** The checks run only the stage's files in `tests/`. Nothing here runs the crates' own unit tests and doc tests; CI would, and so would the reviewer. Run them yourself with `cargo test --workspace`. It stops at the first crate with a failing test; `cargo test --workspace --no-fail-fast` runs them all and lists every failure at the end.

<!-- stage: stretch1 -->
Comments 4 and 5 don't say anything is broken. They ask for a different design: `Gap` should borrow its two entries from the timesheet, as `Overlap` does, rather than clone them, and `gaps` should hand back an iterator rather than build a `Vec`. Change them to these, and derive `Copy` for `Gap` as `Overlap` does:

```rust
pub struct Gap<'a> {
    pub date: Date,
    pub start: TimeOfDay,
    pub end: TimeOfDay,
    pub before: &'a Entry,
    pub after: &'a Entry,
}

impl Gap<'_> {
    pub fn duration(&self) -> Duration
}

impl Timesheet {
    pub fn gaps(&self) -> impl Iterator<Item = Gap<'_>>
}
```

**The tests are written for the new types**, so when they arrive `cargo test --test stretch1` doesn't build until you've made the change. Among the errors, with the lines in between cut (`...`):

```
error[E0107]: struct takes 0 lifetime arguments but 1 lifetime argument was supplied
  --> tests/stretch1.rs:22:14
   |
22 |     let gap: Gap<'_> = sheet.gaps().next().expect("a gap on Monday morning");
   |              ^^^---- help: remove the unnecessary generics
   |              |
   |              expected 0 lifetime arguments
   |
note: struct defined here, with 0 lifetime parameters
...

error[E0599]: no method named `filter` found for struct `Vec<Gap>` in the current scope
  --> tests/stretch1.rs:52:10
   |
...
52 |         .filter(|gap| gap.duration() >= Duration::from_minutes(30))
   |          ^^^^^^ `Vec<Gap>` is not an iterator
   |
help: call `.into_iter()` first
...
```

Both helps are about the test's lines, and the test is right. The change goes in `sheet.rs`.

**An iterator that borrows.** The iterator `gaps` returns reads the timesheet, so it can't outlive it, and the signature has to say so. `'_` in `Gap<'_>` is the lifetime of `&self`, and naming it in the item type is enough for the compiler to know the iterator holds on to it. When the item type doesn't name it, you add `+ '_`, as here on something that isn't the exercise:

```rust
impl Shelf {
    /// The pages in each book, which only borrows the shelf for as long as it runs.
    fn page_counts(&self) -> impl Iterator<Item = u32> + '_ {
        self.books.iter().map(|book| book.pages)
    }
}
```

Without the `+ '_`, rustc stops with:

```
error[E0700]: hidden type for `impl Iterator<Item = u32>` captures lifetime that does not appear in bounds
```

Its help there suggests `+ use<'_>` instead, which does the same job here but needs Rust 1.82, and hourline promises to build on 1.74; `+ '_` works on both.

**A closure that remembers.** Finding gaps means knowing, at each entry, which earlier entry ends last. A closure can keep that in a variable it owns and changes from one call to the next, but only if it takes ownership with `move`. Without it, the closure borrows a local variable the function is about to drop. The same goes for the sorted `Vec` the function builds: an iterator from its `iter()` borrows it, while `into_iter()` takes it along. Those two mistakes are these errors, with your own variables' names in them:

```
error[E0373]: closure may outlive the current function, but it borrows `latest`, which is owned by the current function
error[E0597]: `spans` does not live long enough
```

Or write a struct that implements `Iterator`, if you'd rather.

Then bring the callers along: `hourline-cli`'s `commands.rs`, and the project's own tests in `sheet.rs`, its doc example among them. No check runs those unit tests or the doc example, so a broken one won't show in the runner; `cargo test --workspace` shows what's left, as CI would.

`tests/stretch1.rs` checks that `gaps` can be stepped through with `next`, filtered, summed and passed to a function that takes `impl Iterator<Item = Gap<'a>>`, and that a gap's `before` and `after` are the timesheet's own entries, the same ones `entries()` returns, so a copy kept somewhere else fails. It can't see how `gaps` is built inside: one that builds the whole `Vec` and returns its `into_iter()` passes, and answers comment 5 in its signature only. The walkthrough says why that's worth avoiding.

<!-- stage: stretch2 -->
Three comments are still open: 2, 3 and 7. Two of them are right, and you should apply them. One is wrong, and you shouldn't. Reviewers are careful and busy, and now and then one is wrong: a suggestion that looks right in a diff can still break something the reviewer didn't have in front of them. Which one, is for you to find out.

Check each of the three the same way, one at a time: make the change, run the project's own tests (`cargo test --workspace --no-fail-fast`), and read the documentation of the code it touches. A comment that breaks nothing isn't proved right by that alone, so ask too whether what it asks for is worth having. Keep the two that are right; put the code back where it isn't.

For a suggestion you're sure is wrong, there are three things you could do:

- `comply`: make the change anyway, because a maintainer asked, and resolve the comment.
- `ignore`: leave the code as it is and resolve the comment without a word.
- `reply`: leave the code as it is and answer the comment with the evidence, so the reviewer can check it for themselves.

Write three answers, each in its own file next to `Cargo.toml`. A check compares each file with its answer, ignoring case and the spaces and line breaks around it:

- `COMMENT.txt`: the number of the comment that is wrong, in digits only: `12`, not `#12` or `Comment 12`.
- `TEST.txt`: the project's own test that fails when that comment is applied, one that was in the pull request before this stage, not one in `tests/stretch2.rs`. Write its function's name alone, the last part of what cargo prints: for `test parse::tests::reads_empty_lines ... FAILED`, write `reads_empty_lines`.
- `ACTION.txt`: what to do with the wrong comment, one word from the list above, in lower case.

`tests/stretch2.rs` checks that `hourline gaps` goes on doing what its documentation and the README say, whichever comments you apply: each of the cases the doc comment lists, and an unknown option being a mistake on the command line. The next stage's tests check that the two right comments were applied.

If you like, write the reply you would post under the wrong comment in `REVIEW.md`. The checks don't read it; the walkthrough has one.

<!-- stage: stretch3 -->
Two things are left. The two comments from the last stage that were right must be in: `tests/stretch3.rs` checks that a `LongDate` honours a width such as `{:<16}`, and that an unknown option to `gaps` says what `gaps` takes, in the words comment 2 suggests.

Then the reviewer's summary asks for one more thing: a description. Write it in `PR.md`, next to `Cargo.toml`, as CONTRIBUTING.md asks: under the headings `## What changed`, `## Why` and `## How it was tested`, in that order, and a last line `Closes #NNN` naming the issue the pull request closes. A title line at the top is fine.

A description is for someone who hasn't seen the code: the reviewer, a user reading the release notes, and you in a year. The usual ways to get it wrong (the tests refuse the plainest form of each, not every form):

- **A title and nothing else**, or the headings with a word or two under each.
- **The diff again, file by file**: "`sheet.rs`: added `Gap`". The reviewer can already see which files changed. Say what the change does.
- **The code described for its own sake**: types and signatures, and nothing about what someone running `hourline` can now do.

The tests in `tests/stretch3.rs` check that:

- the three headings are there, once each and in order (any of `#`, `##` or `###`);
- each part has at least 12 words of prose outside code (outside fenced blocks and `inline code`);
- *What changed* mentions `hourline gaps` and `--at-least`, and no file (`.rs`, `crates/`, `Cargo.toml`, `README.md`, `CHANGELOG.md`);
- *How it was tested* says which tests you ran with `cargo test`;
- the last line is `Closes #` and the issue's number, which isn't the pull request's own.

They can't tell whether what you wrote is true or useful, and a description of the code in plain prose with no backticks passes them; the reviewer can tell.  Write what you would want to read.

**Clippy and rustfmt.** The `clippy` check runs `cargo clippy --all-targets -- -D warnings` from the root, which lints all three crates' code and the root's tests; CONTRIBUTING.md's `cargo clippy --workspace --all-targets -- -D warnings` also lints each crate's own unit tests, so run that one too. If a caller still turns the iterator into an iterator, clippy says so:

```
error: useless conversion to the same type: `impl std::iter::Iterator<Item = hourline_core::Gap<'_>>`
```

Fix what it finds; a test fails if the crates' source has an `#[allow(clippy::...)]` or the like. `cargo fmt --check` must pass. Everything from the earlier stages must still pass. The project's own unit and doc tests aren't run by any check; run `cargo test --workspace` before you call it done, as CI will.
