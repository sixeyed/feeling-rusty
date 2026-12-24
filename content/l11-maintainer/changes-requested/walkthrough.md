<!-- stage: core -->
Read a review once through before touching anything, and sort the comments. Three of these say something is wrong now: 1 (the wrong error), 6 (a crash) and 8 (a missing test, and a bug the reviewer suspects behind it). The others ask for a different design or make a suggestion, and those can wait until the defects are gone.

**Comment 1.** `CliError`'s documentation is plain: `Usage` is "the command line was wrong", and `exit_code` gives it 2, which scripts rely on. `Parse` is for a mistake inside a timesheet, and has to invent a line 0 to hold one. The value of `--round` already goes through `invalid`, which makes a `Usage` from any error's message, so `--at-least` can too:

```rust
"--at-least" => parsed.at_least = value(&mut args, arg)?.parse().map_err(invalid)?,
```

`ParseError` is then unused in `args.rs`; the compiler says so.

**Comments 6 and 8 are one loop.** Write the test comment 8 asks for first: two days, the first ending before the second starts on the clock. It fails, with a gap reported "between" Monday's last entry and Tuesday's first. The loop compares times and never dates, and `latest` carries Monday's entry into Tuesday. The same loop starts with `spans[0]`, which is comment 6's panic.

Both go away if `latest` is an `Option` that starts as `None` and is reset whenever the date changes. No first element is needed, an empty list never enters the loop, and each day starts afresh:

```rust
let mut gaps = Vec::new();
// The entry that ends last of those so far today.
let mut latest: Option<&Entry> = None;
for entry in spans {
    let Some((start, end)) = entry.span() else {
        continue;
    };
    let Some(before) = latest.filter(|before| before.date == entry.date) else {
        latest = Some(entry);
        continue;
    };
    let Some((_, covered)) = before.span() else {
        continue;
    };
    if covered < start {
        gaps.push(Gap {
            date: entry.date,
            start: covered,
            end: start,
            before: before.clone(),
            after: entry.clone(),
        });
    }
    if end > covered {
        latest = Some(entry);
    }
}
gaps
```

The test that goes in `tests/gaps.rs`:

```rust
#[test]
fn the_night_between_two_days_is_not_a_gap() {
    let (result, output) = hourline(
        &["gaps", "-"],
        "2026-11-02 Mon\n\
         09:00-12:00  acme/app     Checkout flow\n\
         2026-11-03 Tue\n\
         13:00-14:00  bramble/api  Webhooks\n\
         14:30-15:00  bramble/api  Webhooks\n",
    );
    result.expect("gaps runs");
    assert_eq!(
        output,
        "Tue 3 Nov 2026   14:00-14:30     30m  between lines 4 and 5\n\
         1 gap, 30m in all\n"
    );
}
```

CONTRIBUTING.md's rule 3 asks for a test with each fix, so the solution also adds one for an all-amounts timesheet and one for `--at-least soon`. A guard such as `if spans.is_empty() { return Vec::new(); }` would also stop the panic, but it leaves the cross-day bug, and two fixes in one loop are easier to get right as one change.

<!-- stage: stretch1 -->
Neither comment is a bug. Comment 4 is about cost: each `Gap` cloned two `Entry`s, each with a `String` and a `Vec<Tag>`, to answer a question that only needed to point at them. `Overlap` already shows the project's answer, a struct that borrows from the timesheet:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap<'a> {
    pub date: Date,
    pub start: TimeOfDay,
    pub end: TimeOfDay,
    pub before: &'a Entry,
    pub after: &'a Entry,
}

impl Gap<'_> {
    pub fn duration(&self) -> Duration {
        self.start.until(self.end).unwrap_or_default()
    }
}
```

Comment 5 is about freedom. A `Vec` in a public signature promises callers a `Vec` for ever; `impl Iterator` promises only that they can step through the gaps, and lets a caller that wants five stop after five. The sort has to happen first, because gaps depend on order, but the sorted list holds only references, and the gaps themselves can come out one at a time:

```rust
pub fn gaps(&self) -> impl Iterator<Item = Gap<'_>> {
    let mut spans: Vec<&Entry> = self
        .entries
        .iter()
        .filter(|entry| entry.span().is_some())
        .collect();
    spans.sort_by_key(|entry| (entry.date, entry.span()));

    // The entry that ends last of those so far today.
    let mut latest: Option<&Entry> = None;
    spans.into_iter().filter_map(move |entry| {
        let (start, end) = entry.span()?;
        let Some(before) = latest.filter(|before| before.date == entry.date) else {
            latest = Some(entry);
            return None;
        };
        let (_, covered) = before.span()?;
        // Sorted by start isn't sorted by end: an entry inside a longer
        // one mustn't take over from it.
        if end > covered {
            latest = Some(entry);
        }
        (covered < start).then_some(Gap {
            date: entry.date,
            start: covered,
            end: start,
            before,
            after: entry,
        })
    })
}
```

`move` gives the closure `latest`, which it changes on every call, and `into_iter` gives the iterator the `Vec`. The loop's body barely changed: `continue` became `return None`, and pushing became returning `Some`.

The tempting shortcut is to keep the loop, build the `Vec` and return `gaps.into_iter()`. The tests pass, because they see only the type, but every gap is still worked out and stored before the caller sees the first, which is what the reviewer asked you not to do. The signature is a promise about what callers may rely on; the body is where the work the comment was about happens.

The callers follow: `commands.rs` drops its `.into_iter()` (clippy would call it a useless conversion), and the doc example collects before it indexes.

<!-- stage: stretch2 -->
Each open comment gets the same treatment: apply it, run everything, read the documentation of what it touches.

**Comment 2** changes a message. Nothing tests the old wording, so nothing fails, and the new one tells someone who typed `--by` what `gaps` takes. Keep it.

**Comment 3** is right about the cause: `LongDate` writes with `write!`, which ignores the width a caller asks for, so `{:<15}` only works on a `String`. Every other `Display` in the project goes through `f.pad`. Fixing it there, rather than at each caller, is the same rule as CONTRIBUTING.md's rule 1:

```rust
impl fmt::Display for LongDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let date = self.0;
        let text = format!(
            "{} {} {} {}",
            date.weekday().short_name(),
            date.day,
            &date.month_name()[..3],
            date.year
        );
        // Through `pad`, so that widths and alignment work in tables.
        f.pad(&text)
    }
}
```

Change only the call in `commands.rs` and the columns go out of line; change both and every test passes.

**Comment 7** is the easy one to accept: short, a branch fewer, and the reason sounds right. `spans` is sorted by start time, so the entry just looked at is the one that started last. But the `if` keeps the entry that *ends* last, and sorted by start isn't sorted by end:

```
$ cargo test --workspace --no-fail-fast
...
test sheet::tests::an_entry_inside_a_longer_one_leaves_no_gap ... FAILED
```

(`cargo build` hints at it too: `end` is now unused.) A workshop from 09:00 to 12:00 with a call from 10:00 to 10:30 inside it: with the suggestion, `latest` becomes the call, and 10:30 to 12:00 is reported as a gap in a workshop that was logged. `gaps`'s doc comment promises otherwise in a bullet of its own, and the README in a sentence.

So the answers are comment `7`, test `an_entry_inside_a_longer_one_leaves_no_gap`, and `reply`. Complying breaks a documented behaviour because a maintainer asked; ignoring leaves the reviewer to find the comment unanswered and ask again. A reply with the evidence lets them check it in a minute:

> I tried this, but it breaks the nested case in `gaps`'s docs: `spans` is sorted by start, not by end, so after 09:00-12:00 and 10:00-10:30 the call would become `latest`, and 10:30-12:00 would show as a gap. `an_entry_inside_a_longer_one_leaves_no_gap` in `sheet.rs` fails with the change. I've kept the `if`, and added a comment above it saying why.

The comment in the code is worth adding, since the next reader will have the same thought.

<!-- stage: stretch3 -->
The reviewer said it in their summary: without a description they had to work out from the diff what the command does and why, and that is slow and easy to get wrong. A review in which the reviewer has to reconstruct the intent is how a suggestion like comment 7 happens; a description that had said "an entry inside a longer one doesn't end it" would have put the case in front of them.

Each heading answers a different reader's question. *What changed* is for someone who will use it: what the command prints, what the option does, and the edge cases it promises. Files and types are in the diff already. A sentence for people using the crates is fine, as long as it isn't the whole section. *Why* is the problem from the issue, in the reporter's terms, not "because #78 asked". *How it was tested* tells the reviewer what they needn't check themselves: which commands you ran, what the tests cover, anything you tried by hand.

```markdown
# Add `hourline gaps`: the time between entries

## What changed

A new command, `hourline gaps`, lists the time on each day that falls between
two entries written as clock times and has nothing logged against it. ...
`--at-least 30m` leaves out anything shorter. ...

## Why

People who keep their time as clock spans lose time when they forget to write
an entry down, and they only find out when the week's total comes up short. ...

## How it was tested

`cargo test --workspace` passes. `tests/gaps.rs` runs the command end to end: ...

Closes #78
```

On GitHub, a closing keyword (`close`, `closes`, `fix`, `fixes`, `resolve`, `resolves` and their past tenses) followed by an issue number, anywhere in the description, links the pull request to the issue, and the issue is closed when the pull request is merged into the default branch. Putting it on a last line of its own is CONTRIBUTING.md's rule, so it's easy to find. Either way it must be the issue's number, not the pull request's own, #140.

The two comments kept from the last stage are checked here, since checking them earlier would have said which comment was wrong. Clippy finds one thing if it's still there: `.into_iter()` on what is now already an iterator, in `commands.rs`. Remove it rather than allow it.
