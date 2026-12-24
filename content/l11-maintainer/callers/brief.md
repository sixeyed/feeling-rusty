You've picked up issue #160 on `hourline`, the plain-text timesheet tool: people who build on its library, `hourline-core`, want to leave out the entries with a tag. `ISSUE.md` holds the issue and its thread, and `callers/` holds copies of two crates other people have built on the library. The next release is 0.4.1, a minor one, so nothing in it may break code that already uses `hourline-core`, including code you can't see and can't change.

<!-- stage: core -->
Write `Timesheet::without_tag`. nashdown has put the signature on your branch, in `crates/hourline-core/src/sheet.rs`, with a `todo!` for a body:

```rust
impl Timesheet {
    pub fn without_tag(&self, name: &str) -> Timesheet
}
```

It gives a timesheet of the entries that aren't tagged `name`, in the order they were in, each one unchanged. `name` may be written with its `#` or without, as `Filter::tag` takes it. It goes after a filter: `sheet.filter(&filter).without_tag("unbilled")`.

**Try the reporter's suggestion first.** ovarga asks for a `without_tag` field on `Filter`, next to `tag`. It's the obvious way in, since `Filter::matches` is where entries are chosen. Add the field, give it a line in `matches`, and run `cargo test --test core`. You'll be stopped by errors from code outside `hourline-core`. Here is the first kind on something that isn't the exercise, a crate called `kitchen` that builds a `kettle::Boil` with a struct literal, after `kettle` added a field `keep_warm`:

```
error[E0063]: missing field `keep_warm` in initializer of `Boil`
 --> src/lib.rs:4:5
  |
4 |     Boil {
  |     ^^^^ missing `keep_warm`
```

Code that takes a value apart with a pattern naming every field stops too, with `error[E0027]: pattern does not mention field ...`. Those in `callers/` you can't fix. `hourline-cli` breaks the same way, but cargo may stop at the callers before it gets there; `cargo check -p hourline-cli` shows its error, and since it's ours, CONTRIBUTING.md's rule 2 says to bring it along. Read where each one is, then take the field out again (`git diff` shows what you've changed, and `git checkout -- crates` puts every file under `crates/` back as it was committed, undoing anything else you've changed there too) and find a way to give `without_tag` its answer that leaves every caller as it is.

**The callers aren't yours.** `billsmith` and `weekboard` stand for code in other people's repositories: they depend on `hourline-core = "0.4"`, so they'll get 0.4.1 on their next `cargo update` and must build with it unchanged. The root package has them as dev-dependencies, so every `cargo test` at the root builds them. They aren't members of the workspace, so `cargo clippy --workspace` and `cargo fmt --all --check` don't touch them.

**What's checked.** `tests/core.rs` calls `without_tag` on its own and after a filter, with and without the `#`, and with a tag nobody used. Two tests, in every stage, are about the callers: one compares each file under `callers/`, and the two lines in the root `Cargo.toml` that build them, with what their authors wrote, and fails if anything there has been changed, added or removed; the other calls both crates and checks they give the answers they gave against 0.4.0. That second test can't build at all if the callers don't.

Nothing checks that you tried the reporter's field first: that part is for you, and it's where the lesson is. CONTRIBUTING.md asks for a changelog bullet too; nothing checks it in this stage.

<!-- stage: stretch1 -->
nashdown's first follow-up: every new option for `Filter` will hit the same wall, so give `hourline-core` a way of choosing entries that the next condition can be added to in a minor release. Add this, next to `Filter`, and export it from the crate's root:

```rust
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection { /* yours to decide */ }

impl Selection {
    pub fn new() -> Selection
    pub fn within(self, range: DateRange) -> Selection
    pub fn project(self, pattern: &str) -> Selection
    pub fn tag(self, name: &str) -> Selection
    pub fn without_tag(self, name: &str) -> Selection
    pub fn matches(&self, entry: &Entry) -> bool
}

impl From<Filter> for Selection
impl Select for Selection
```

`new` and `default` keep everything. `within`, `project` and `tag` keep what the `Filter` methods of the same names keep, and every condition must hold. `without_tag` leaves out the entries with that tag, `#` or not; called a second time, it leaves out that tag as well. A `Selection` made from a `Filter` keeps exactly what the filter keeps, and since it implements `Select`, `sheet.select(&selection)` takes one.

**Why not change `Filter`?** The Cargo Book's semver chapter has the fix for this, `#[non_exhaustive]` and private fields, and it's worth trying both on `Filter` before you go further. On `kettle` again, marking `Boil` `#[non_exhaustive]`, then instead making one of its fields private, stops `kitchen` with:

```
error[E0639]: cannot create non-exhaustive struct using struct expression
error[E0451]: field `celsius` of struct `Boil` is private
```

and a pattern on a non-exhaustive struct that has no `..` gives ``error[E0638]: `..` required with struct marked as non-exhaustive``. Run `cargo test --test stretch1` with each change in `Filter`, read which callers stop and why, and put `Filter` back. `Filter` stays as it is, for the code already using it; `Selection` is where the next option goes.

**What's checked.** `tests/stretch1.rs` builds selections with each method and compares what they keep with what a `Filter` keeps. It also reads `crates/hourline-core/src` as text to find `pub struct Selection`, and fails unless code outside the crate couldn't build one with a struct literal: either no field of it is `pub`, or it's marked `#[non_exhaustive]`. How you store its conditions inside is up to you. The two caller tests run here too.

<!-- stage: stretch2 -->
The second follow-up: `Timesheet::dates` gives an `Option<DateRange>`, while `DateRange::dates` gives every date in a range, and gquayle's loop shows what that mix-up costs. Give it a better name, and keep the old one working until 0.5.0:

```rust
impl Timesheet {
    pub fn date_range(&self) -> Option<DateRange>
}
```

`date_range` does what `dates` does now. `dates` stays, gives the same answer by calling `date_range`, and is marked deprecated, with `since = "0.4.1"` and a `note` that names `date_range`. The attribute takes both keys, as here on something that isn't the exercise:

```rust
impl Kettle {
    #[deprecated(since = "1.3.0", note = "renamed to `boil`")]
    pub fn heat(&self) {
        self.boil()
    }
}
```

Code that calls a deprecated function still builds, with a warning that quotes the note:

```
warning: use of deprecated method `kettle::Kettle::heat`: renamed to `boil`
```

You'll see that warning from both crates in `callers/`, which is what a deprecation is for: they go on building, and their authors are told what to change when they're ready. Code of ours that calls `dates` is another matter. This stage runs `cargo clippy --all-targets -- -D warnings`, which turns every warning in hourline's own crates' libraries (and the root's tests) into an error, and one of those libraries calls `dates`. Its output ends with a help line, "to override `-D warnings` add `#[allow(deprecated)]`". Don't: move our code to the new name, so the only code still warned is code that hasn't had the chance to move. The callers aren't workspace members, so the same command reports their warnings and doesn't fail on them.

Under `## [Unreleased]` in `CHANGELOG.md`, add a `### Deprecated` heading with a bullet that names `dates` and `date_range` and ends with the issue's number in brackets, as CONTRIBUTING.md's rule 4 asks.

**What's checked.** `tests/stretch2.rs` calls `date_range`, and calls `dates` under `#[expect(deprecated)]`. The file starts with `#![deny(unfulfilled_lint_expectations)]`, so until `dates` is deprecated it doesn't build, and says `error: this lint expectation is unfulfilled`. It reads the attribute on `pub fn dates(&self)` for `since = "0.4.1"` and a `note` naming `date_range`, and its body for a call of `date_range`, so the old name forwards rather than keeping a copy; fails if any file under `crates/*/src` or `src/` allows or expects the `deprecated` lint, or a manifest or `.cargo/config.toml` mentions it; and reads the changelog's `### Deprecated` bullet. Clippy runs last, and the caller tests run here too.

<!-- stage: stretch3 -->
At the end of `ISSUE.md`, tbirchwood lists four more changes people want in `hourline-core`, and asks which could go in a minor release and which would have to wait for a major one. For each, decide `major` or `minor`, and write that one word in a file next to `Cargo.toml`. A check compares each file with its answer, ignoring case and the spaces and line breaks around it:

- `TRAIT.txt`: proposal 1, the second method on `Select`.
- `VARIANT.txt`: proposal 2, the third variant of `Logged`.
- `PARAMETER.txt`: proposal 3, `from_entries` taking `impl IntoIterator<Item = Entry>`.
- `FEATURE.txt`: proposal 4, the `iso-weeks` feature, on by default.

hourline is at 0.4.0, and the Cargo Book's semver chapter (https://doc.rust-lang.org/cargo/reference/semver.html) explains how its words fit a version like that: "Initial development releases starting with '0.y.z' can treat changes in 'y' as a major release, and 'z' as a minor release." So a major change means 0.5.0, and a minor one can go in 0.4.1. Answer each as that chapter classifies the change, and be able to say which section of it settles the question; the check reads only the word.

**Try each one.** You have something better than a guess: make the change in `hourline-core`, exactly as the proposal says, run `cargo test --test core` (whose own tests use none of the four), read what fails and where, and then put it back. That's easiest with your work so far committed: `git add -A`, then `git commit -m "core: Leave out entries with a tag (#160)"` (if git asks who you are, `git config user.name "Your Name"` and `git config user.email you@example.org` tell it, for this repository only). After that, `git checkout -- crates` undoes a trial and nothing else. Each proposal says what it brings along in hourline's own code, and an error there, such as `error[E0283]: type annotations needed`, `error[E0004]: non-exhaustive patterns` or `error[E0046]: not all trait items implemented`, is ours to fix as part of the change. What decides the answer is whether code we can't change still builds, and what the chapter says about that kind of change in general, not only about these two crates.

A tool does this comparison for real: `cargo semver-checks` compares a crate's public API with its last published release. It isn't installed here and nothing needs it; the walkthrough says what it would report for each.

**What's checked.** The four answers. `tests/stretch3.rs` checks that, after your trials, `Select` can still be implemented with its one method, a `match` on `Logged` with two arms still builds, and `from_entries` still takes a `Vec<Entry>`, so leave each proposal out once you've tried it. The caller tests run too, then `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. No check runs the crates' own unit and doc tests: `cargo test --workspace` does, as CI will, and the `sheet.rs` tests that call `dates` are yours to move to the new name.
