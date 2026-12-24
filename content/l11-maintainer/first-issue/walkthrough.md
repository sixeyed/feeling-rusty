<!-- stage: core -->
Choosing comes first, and it is mostly reading. Each issue that isn't ready says so in its own way:

- **#118** is the tempting one: small, and labelled `good first issue`. But it has an assignee, lstrand asked for it and got it, and a draft pull request is linked. It's taken.
- **#113** is `needs repro`. A maintainer tried CRLF line endings and a byte-order mark and the totals came out right, asked for the file, and heard nothing. There's no failing case to fix.
- **#109** is `needs decision`, and the maintainers disagree in the comments. The last one asks for no pull request yet.
- **#104** is `epic`. A maintainer lists half a dozen pieces of work and says it will be split before anyone starts.
- **#121** has a maintainer who reproduced it and agrees what's right, no assignee, and "open to anyone". It's ready. On a real tracker, now is when you comment to say you're taking it.

Then the code, starting from what the reporter can see. The wrong text is the heading, so search for it:

```
$ git grep -n "Week of" crates/
crates/hourline-report/src/grouping.rs:147:    /// Writes the key for people: "Mon 2 Nov 2026", "Week of Mon 2 Nov
crates/hourline-report/src/grouping.rs:152:            GroupKey::Week(start) => format!("Week of {}", start.long()),
crates/hourline-report/src/render/markdown.rs:13:/// | Week of Mon 26 Oct 2026 | | 9h 00m | 9.00 |
crates/hourline-report/src/render/text.rs:16:/// Week of Mon 26 Oct 2026    9h 00m
crates/hourline-report/src/render/text.rs:19:/// Week of Mon 2 Nov 2026     2h 00m
```

Doc comments aside, one line writes the heading, and it prints whatever date is inside `GroupKey::Week`. That date is set a hundred lines up, in `Grouping::keys`:

```rust
Grouping::Week => vec![GroupKey::Week(entry.date.week_start())],
```

`hourline-report` only passes the date along; `week_start` belongs to `Date`, and `cargo tree` says `hourline-report` gets `Date` from `hourline-core`. Its doc comment there promises "the Monday that starts this date's week". Ask it:

```rust
#[test]
fn what_does_week_start_say() {
    let monday: hourline_core::Date = "2026-11-02".parse().unwrap();
    assert_eq!(monday.week_start(), monday);
}
// left: Date { year: 2026, month: 11, day: 1 }
```

A Monday's week starting the day before is the bug, and it's in the function that does the arithmetic, not in the report that prints it.

```
ISSUE.txt      121
CRATE.txt      hourline-core
FUNCTION.txt   week_start
```

Answering `hourline-report` is the usual mistake: it's where the symptom is, and where a quick fix would go, but the report asks a question and prints the answer it's given. Its own test, `groups_entries_by_week`, only checks how many weeks there are, which is why it never caught this.

<!-- stage: stretch1 -->
Write the week out before touching anything. For Mon 2 to Sun 8 November the function should say Mon 2 every time. It says Sun 1 for Monday to Saturday, and Sun 8 for the Sunday. Every day is a day early except Sunday, which is six days late: the function finds the Sunday on or before the date, as if weeks started on Sunday.

The code shows why:

```rust
pub fn week_start(self) -> Date {
    // Day zero, 1970-01-01, was a Thursday.
    let into_week = (self.days_since_epoch() + 4).rem_euclid(7);
    self.add_days(-into_week)
}
```

Thursday is three days after Monday and four after Sunday. `+ 4` counts days since Sunday. `weekday`, a few lines above, gets the same count right with `+ 3`, so the project already has a correct answer for "how far is this from Monday". Use it:

```rust
/// The Monday that starts this date's week.
///
/// Weeks run from Monday to Sunday, as in ISO 8601, so a Monday is its
/// own week start and a Sunday's is the Monday six days before it.
pub fn week_start(self) -> Date {
    self.add_days(-i64::from(self.weekday().days_from_monday()))
}
```

Changing `+ 4` to `+ 3` passes too, but leaves two copies of the same magic number to drift apart again. Building on `weekday` means one place knows what day it is.

The fix that doesn't pass is the one where the symptom is: working out the Monday in `Grouping::keys` and leaving `week_start` alone. The report comes out right, and every other caller, now and later, still gets a Sunday from a function that promises a Monday. The tests call `week_start` directly for that reason.

The project's existing tests in `date.rs` all passed with the bug. One checks that the week start is never after the date and within six days of it; the other that seven days from a week start share it. Both hold just as well for Sunday-to-Saturday weeks. The solution adds one that names an actual Monday.

<!-- stage: stretch2 -->
A fix that makes a function do what its documentation says can still break things, because code written against the old behaviour may have learned to cope with it. Search for every caller. Here is the search on the tree as the solution leaves it after stretch 1, with `week_start` fixed and a new unit test beside it, and nothing else changed:

```
$ git grep -n "week_start(" crates/
crates/hourline-cli/src/period.rs:43:    let monday = date.week_start().add_days(1);
crates/hourline-core/src/date.rs:236:    pub fn week_start(self) -> Date {
crates/hourline-core/src/date.rs:401:        assert_eq!(date("2026-11-02").week_start(), date("2026-11-02"));
crates/hourline-core/src/date.rs:402:        assert_eq!(date("2026-11-04").week_start(), date("2026-11-02"));
crates/hourline-core/src/date.rs:403:        assert_eq!(date("2026-11-08").week_start(), date("2026-11-02"));
crates/hourline-core/src/date.rs:404:        assert_eq!(date("2026-11-01").week_start(), date("2026-10-26"));
crates/hourline-core/src/date.rs:412:            let start = day.week_start();
crates/hourline-core/src/date.rs:419:        let start = date("2026-11-04").week_start();
crates/hourline-core/src/date.rs:421:            assert_eq!(start.add_days(offset).week_start(), start);
crates/hourline-report/src/grouping.rs:57:            Grouping::Week => vec![GroupKey::Week(entry.date.week_start())],
```

Your own fix and tests will move the `date.rs` lines about. Leaving out the definition and the unit tests below it, there are two callers. The report's uses the answer as it is, so stretch 1 already put it right. The command's doesn't:

```rust
/// The week `date` is in, Monday to Sunday.
fn week_of(date: Date) -> DateRange {
    // Reports run Monday to Sunday.
    let monday = date.week_start().add_days(1);
    DateRange::new(monday, monday.add_days(6)).expect("a week ends after it starts")
}
```

Whoever wrote `--this-week` (the changelog says 0.3.0) saw a Sunday come back, and stepped forward a day where they were, instead of fixing `week_start`. It was nearly right: on a Sunday it gave the following week, a bug nobody had reported. With `week_start` fixed, the `+ 1` turns every week into Tuesday to Monday. Take it out:

```rust
/// The week `date` is in, Monday to Sunday.
fn week_of(date: Date) -> DateRange {
    let monday = date.week_start();
    DateRange::new(monday, monday.add_days(6)).expect("a week ends after it starts")
}
```

The comment goes too: the code now says what it meant.

This is what CONTRIBUTING.md's first two rules are about. A workaround in a caller turns one bug into two: the original, and a dependency on it that breaks the day someone fixes it. Here the callers are all in one workspace, so a search finds them. For a published crate, the callers are other people's code, which you can't search. That's why a change in what a public function returns needs a changelog entry, and sometimes a major version.

The `--this-week` fix is visible to users on Sundays, so it earns a changelog bullet of its own in the next stage.

<!-- stage: stretch3 -->
The regression test is the one that would have caught the bug: a Sunday, and the Monday it belongs to.

```rust
// tests/regression.rs
use hourline_core::{Date, Timesheet};
use hourline_report::{Grouping, Report, ReportOptions};

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

#[test]
fn a_sunday_belongs_to_the_week_that_started_the_monday_before() {
    // Sun 8 Nov 2026 ends the week of Mon 2 Nov.
    assert_eq!(date("2026-11-08").week_start(), date("2026-11-02"));
    assert_eq!(date("2026-11-02").week_start(), date("2026-11-02"));
}

#[test]
fn a_weekly_report_puts_sunday_with_the_days_before_it() {
    let sheet = Timesheet::parse("2026-11-06 Fri\n1h internal\n2026-11-08 Sun\n2h internal\n")
        .expect("the timesheet reads");
    let options = ReportOptions {
        grouping: Grouping::Week,
        ..ReportOptions::default()
    };
    let report = Report::build(&sheet, &options);
    assert_eq!(report.groups.len(), 1, "Friday and Sunday are one week");
    assert_eq!(report.groups[0].key.to_string(), "Week of Mon 2 Nov 2026");
}
```

The first pins the function, the second the behaviour users saw. Undo the fix and both fail; put it back and both pass.

The changelog entry is for someone deciding whether this release changes their numbers:

```markdown
### Fixed

- Weekly reports run from Monday to Sunday, as the README says. They used to start on Sunday, so a Sunday's time was counted in the following week and every heading named a Sunday (#121).
- `--this-week` and `--last-week` on a Sunday are the week that Sunday ends. They used to be the week after (#121).
```

The two clippy findings are in code the issue never touched, and CONTRIBUTING.md says to fix them anyway:

```rust
// hourline-core, entry.rs: manual_strip
match text.strip_prefix('#') {
    Some(name) => Tag::new(name),
    None => Err(ErrorKind::InvalidTag(text.to_string())),
}

// hourline-report, render/text.rs: needless_range_loop
for (indent, label, time) in &rows {
```

`strip_prefix` also says what the code means. `&text[1..]` can't panic here, since the `starts_with('#')` before it guarantees a one-byte `#` at the front, but that safety lives in two lines that have to agree: change the prefix to something longer and the slice is quietly wrong. `strip_prefix` checks and slices in one step. Before you call it done, run the CI commands from CONTRIBUTING.md yourself, so that the first person to see a red build is you. The last of them needs Rust 1.74 installed; without it, clippy's `incompatible_msrv` lint, which reads `rust-version`, still catches a standard-library function newer than 1.74, though not newer language features.
