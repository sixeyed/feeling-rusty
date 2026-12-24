<!-- stage: core -->
Take the issues one at a time and imagine opening a pull request for each tomorrow. For which of them would a maintainer, or another contributor, be surprised or put out? Then, for the one where nobody would be, start where its reporter started: with what they could see in the output.

---

A tracker says "not yet" with an assignee or a linked pull request, a `needs decision` label, a `needs repro` label, or an `epic` label with a maintainer asking for the work to be split, and four of the issues carry one of those, backed up by their comments. For the code, remember that the text in the output was written in the source: search for a few words from the part of the report that is wrong, then follow the value printed there back to where it is worked out, crossing from crate to crate as the calls do.

---

Search for `Week of`. It's written by `GroupKey`'s `Display` in `hourline-report`'s `grouping.rs`, and the date inside a `GroupKey::Week` is worked out in `Grouping::keys`, by calling something else. Go to that call's definition (your editor's "go to definition", or the item in `cargo doc`), read its doc comment, and try it on a Monday and on a Sunday in a quick test before you decide whether it is the one that's wrong.

<!-- stage: stretch1 -->
Before changing anything, write down what the function should give for each day of one week, Monday to Sunday, and what it gives now. Which days are wrong, and by how much? That tells you what kind of mistake to look for.

---

The function counts from day zero, 1 January 1970, which was a Thursday. `Date::weekday` counts from the same day and gets every day right, and `Weekday` has a method that says how many days a day is after Monday.

---

In `hourline-core`'s `date.rs`, `week_start` works out how far into its week a date is with its own offset from day zero. Compare that offset with the one `weekday` uses, then have `week_start` step back by the date's distance from Monday, taken from what `weekday` already knows rather than from a second magic number.

<!-- stage: stretch2 -->
Your fix is right, so anything that is wrong now must have been making up for the old answer. Look for code that does something to the result of `week_start` before it uses it.

---

A caller can be in either of the crates that depend on `hourline-core`. Search for `week_start(` across `crates/`, leaving out the tests, and for each place ask two questions: what did this code want, a Monday or something else? And what does it do to the answer it gets?

---

There are two callers. `Grouping::keys` in `hourline-report` uses the answer as it is, so your fix has already put it right. `week_of` in `hourline-cli`'s `period.rs` was written against the old answer and corrects it, and the correction is now a mistake of its own. Decide what `week_of` should do with an answer that is already a Monday, and check the comment beside it still says something true.

<!-- stage: stretch3 -->
A regression test proves something only once you've seen it fail. What is the smallest thing that showed the bug, and how will you check your test fails without your fix? For the changelog, read your bullet as the reporter would: they've never seen `week_start`.

---

The smallest case is one date's week start, through the public API, for a day the old code got wrong. Changelog bullets go under the Keep a Changelog headings `### Added`, `### Changed` and `### Fixed`. For clippy, run the command from the brief and read each lint's explanation: every one says the idiom it wants. There are two lints, in two different crates.

---

Create `tests/regression.rs` with a test that asks `hourline_core::Date` for a Sunday's week start and compares it with the Monday six days before; undo your fix to see it fail, then put the fix back. Under `## [Unreleased]`, add `### Fixed` and a bullet saying, from the user's side, where a Sunday's time used to go in a weekly report and what the headings said, ending `(#121)`. The two lints are `manual_strip`, in the `FromStr` impl for `Tag` in `hourline-core`'s `entry.rs`, and `needless_range_loop`, in `render` in `hourline-report`'s `render/text.rs`.
