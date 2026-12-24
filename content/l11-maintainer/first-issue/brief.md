You'd like to start contributing to `hourline`, a plain-text timesheet tool, and the maintainers have said any issue that's ready is yours to take. The whole repository is in your workspace: three crates and a couple of thousand lines, too many to read from top to bottom, and you don't need to. `ISSUES.md` holds the five open issues, exported from the tracker with their labels, assignees and comments. `README.md` says what hourline does and how the source is laid out, and `CONTRIBUTING.md` says what the maintainers expect from a pull request. Nobody is going to tell you which issue to take or where its code is. Working that out is the job.

<!-- stage: core -->
Read the five issues and decide which one is ready to work on. Then find the code it concerns, without reading the whole project.

**Is it ready?** A tracker rarely says "don't take this one" in so many words. It shows it:

- **Someone has it already.** There's an assignee, someone has said they're on it, or a pull request is linked. Starting anyway means two people doing the same work, and one of them wasting it.
- **It's waiting for a decision.** A `needs decision` label, or maintainers still discussing how it should behave. Code written now will probably be thrown away.
- **Nobody can make it happen.** A `needs repro` label, and a maintainer who tried and couldn't. Until someone can reproduce a bug, there's nothing to test a fix against.
- **It's too big.** An `epic` label, or a maintainer saying it has to be split up first. One huge pull request is hard to review and slow to merge.
- **It's ready** when a maintainer has confirmed it (for a bug, reproduced it), nobody is assigned, and nothing on it is waiting for anything. Labels help, but read the comments too: a label can be out of date, and a comment usually isn't.

Exactly one of the five is ready.

**Finding your way in.** A few tools take you from a symptom to the code that causes it:

- `cargo tree` shows how the crates depend on each other, so you know which crate can call which. In this workspace (paths shortened):

  ```
  $ cargo tree
  l11-first-issue v0.4.0 (/…)
  ├── hourline-cli v0.4.0 (/…/crates/hourline-cli)
  │   ├── hourline-core v0.4.0 (/…/crates/hourline-core)
  │   └── hourline-report v0.4.0 (/…/crates/hourline-report)
  │       └── hourline-core v0.4.0 (/…/crates/hourline-core)
  ├── hourline-core v0.4.0 (/…/crates/hourline-core)
  └── hourline-report v0.4.0 (/…/crates/hourline-report) (*)
  ```

  The root package is only there to hold the end-to-end tests. `cargo tree -i hourline-core` turns it round and shows everything that depends on that crate.
- `cargo doc --workspace --no-deps --open` builds the API documentation for all three crates and opens it in your browser. It ends with a line such as `Generated /…/target/doc/hourline_cli/index.html and 4 other files`; where no browser opens, open that file yourself. Every public type and function is there with its doc comment, one click from the code that uses it.
- **Search for text you can see.** An error message or a heading in the output was written somewhere in the source. `git grep -n "is not a project"` (or `grep -rn` in `crates/`, or your editor's search across files) finds the message the command prints for a bad project name, and shows it lives in `hourline-core`'s `error.rs`, not in the command that printed it. (The other hits are tests that check the message.)
- **Follow a test.** A test that exercises the behaviour names the functions it calls. `cargo test -p hourline-core overlap` runs only the tests in that crate whose names contain `overlap`, and `cargo test --workspace` runs every crate's tests (plain `cargo test` here runs only the root package's).

Then write three answers, each in its own file next to `Cargo.toml`. A check compares each file with its answer, ignoring case and the spaces and line breaks around it, so write exactly the form asked for and nothing else:

- `ISSUE.txt`: the number of the issue that is ready, in digits only: `57`, not `#57`.
- `CRATE.txt`: the crate where the mistake is, by its package name, as `cargo tree` prints it and its `Cargo.toml` names it: `mytool-parse`, not `mytool_parse` or `crates/mytool-parse`.
- `FUNCTION.txt`: the function whose answer is wrong, the one a fix would change, by its name alone: `parse_line`, not `Parser::parse_line` or `parse_line()`. Not a function that only passes the wrong answer along or prints it.

The symptom and the mistake aren't always in the same place. Before you answer, check that the function really does return the wrong thing: a quick test, or a look at its doc comment beside its code, will tell you.

<!-- stage: stretch1 -->
Fix the issue. `CONTRIBUTING.md` rule 1: fix it where the mistake is, not where the symptom shows.

The tests in `tests/stretch1.rs` check that:

- `hourline_core::Date::week_start` is the Monday on or before the date, for every day of the week, Sunday included, and across the ends of months and years and over a leap day;
- a report grouped by week puts a Sunday in the week it ends, and its headings name the Mondays, in the text and the CSV output: the reporter's own timesheet gives the report they expected;
- grouping by day and by month is unchanged.

They call the function directly as well as through a report, so a fix in the report code that leaves the function wrong doesn't pass.

The project's own tests must still pass too: run `cargo test --workspace`, not just `cargo test`.

<!-- stage: stretch2 -->
Your fix changed what `week_start` returns on every day of the week: it used to give a Sunday and now gives a Monday. Anything in the workspace that relied on the old answer may now be wrong. `CONTRIBUTING.md` rule 2: if your change alters what a public function returns, find everything in the workspace that calls it, check each one, and bring along the ones that need it, in the same pull request.

Find every caller. `cargo tree -i hourline-core` tells you which crates could have one, and a search for the function's name finds them. For each, work out what it does with the answer and whether it is right now. Not every caller needs changing; one does.

The tests in `tests/stretch2.rs` run the command with a fixed date for today, and check that:

- `--this-week` is Monday to Sunday of today's week, whether today is a Monday, a Wednesday or a Sunday;
- `--last-week` is the Monday to Sunday before it;
- a weekly report of `--this-week` has exactly one week in it;
- `--this-month` is still the calendar month.

Everything from the earlier stage must still pass, so putting `week_start` back the way it was doesn't help.

<!-- stage: stretch3 -->
The code is right. Now make the pull request one the maintainers can merge without a round of review comments. Work through `CONTRIBUTING.md`:

- **A regression test.** Create `tests/regression.rs` with at least one `#[test]` that fails on the original code and passes on yours. This is checked for real: your file is run against the repository as it was when you started, where it must fail, and against your code, where it must pass. Use the public API, as someone using the crates would, keep it small and deterministic, and name it for the behaviour it protects, not the issue number.
- **A changelog entry.** Under `## [Unreleased]` in `CHANGELOG.md`, beneath a `### Fixed` heading, add a bullet for the fix, written for people who use hourline: what was wrong from their side, not which function you edited. The tests look for a bullet under `### Fixed` that mentions weeks and Sunday or Monday, and that ends with the issue's number as `CONTRIBUTING.md` asks, `(#121)`. A bullet that names the code, such as `week_start`, `Date::` or `hourline-core`, fails: that's a note for developers, not users. Leave the released sections and the version number alone.
- **Clippy.** The check runs `cargo clippy --all-targets -- -D warnings` from the root, which lints all three crates' code and the root's tests; CONTRIBUTING.md's `cargo clippy --workspace --all-targets -- -D warnings` also lints each crate's own unit tests, so run that one too. Neither is clean at the moment, and the warnings aren't in code you have touched. Fix them properly: a test fails if the crates' source has an `#[allow(clippy::...)]` or the like, or a `Cargo.toml` sets a lint to `"allow"`.
- **Formatting.** `cargo fmt --check` must pass.
- **No new dependencies.** The tests check every crate's `[dependencies]`.

Everything from the earlier stages, and the project's own tests, must still pass.
