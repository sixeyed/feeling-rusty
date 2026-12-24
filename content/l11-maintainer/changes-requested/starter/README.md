# hourline

Timesheets as plain text, and the reports you need from them: hours by project for an invoice, by week for a timesheet system, by tag to see where the reviews went.

You keep your time in a text file, one day at a time:

```
2026-11-02 Mon
09:00-10:30  acme/website   Header layout   #design
10:45-12:15  acme/website   Header layout   #design
1h           internal       Planning
14:15-17:00  bramble/api    Pagination      #bug
```

and `hourline` adds it up:

```
$ hourline report --by week --then-by project samples/november.hours
Mon 2 Nov 2026 to Wed 11 Nov 2026

Week of Mon 2 Nov 2026  28h 15m
  acme/app               9h 45m
  acme/website           4h 30m
  bramble/api           10h 15m
  internal               3h 45m
Week of Mon 9 Nov 2026  18h 30m
  acme/app               6h 00m
  acme/website           5h 00m
  bramble/api            6h 30m
  internal               1h 00m

Total                   46h 45m
```

hourline has no dependencies, needs no network and keeps nothing anywhere but your file.

## The timesheet format

- A **date line** starts a day: `2026-11-02`, optionally followed by the day's name (`Mon` or `Monday`). If the name is there it must match the date, which catches a lot of copy-and-paste mistakes.
- An **entry** belongs to the date line above it. It has a time, a project, and then anything you like as a description:
  - the time is either a span of the clock, `09:00-10:30`, or an amount: `1h30m`, `2h`, `45m`, `1:30` and `1.5h` all mean what you would expect. An entry can't run past midnight; write it as two entries.
  - the project is `client/project` (`acme/website`), or just a name (`internal`) for work with no client. Names use lower-case letters, digits, `-` and `_`.
  - a word starting with `#` anywhere in the description is a tag: `#review`, `#bug`.
- Blank lines are ignored, and so are lines starting with `#`.

Mistakes are reported with the file and line: `november.hours: line 14: 2026-11-10 is a Tuesday, not a Wednesday`.

## Commands

```
hourline report [options] <timesheet>...   the time, grouped
hourline total  [options] <timesheet>...   just the total
hourline check  <timesheet>...             look for mistakes and overlapping entries
hourline gaps   [--at-least <duration>] <timesheet>...
                                           the time between entries
hourline help                              every option
```

`report` groups `--by` day, week, month, client, project (the default) or tag, and `--then-by` a second of those inside each group. Weeks run from Monday to Sunday, as in ISO 8601. Output is a text table, or `--format markdown` or `--format csv` (minutes and decimal hours, for a spreadsheet).

`--this-week`, `--last-week`, `--this-month` and `--last-month` limit a report to those dates, counted from today; `--from` and `--to` take dates of your choosing. `--project acme` keeps one client's projects, and `--tag review` one tag's entries. `--round 15m` rounds each entry to the nearest quarter of an hour, and `--round-up 6m` rounds each one up to tenths of an hour.

`gaps` lists the time between entries on each day that nothing is logged against, with the timesheet's lines either side, so you can see what you forgot to write down:

```
$ hourline gaps --at-least 30m samples/november.hours
Mon 2 Nov 2026   12:15-13:00     45m  between lines 6 and 7
Tue 3 Nov 2026   12:30-13:30  1h 00m  between lines 11 and 12
Wed 4 Nov 2026   12:00-13:00  1h 00m  between lines 16 and 17
Mon 9 Nov 2026   12:00-13:00  1h 00m  between lines 29 and 30
Tue 10 Nov 2026  12:45-13:45  1h 00m  between lines 34 and 35
5 gaps, 4h 45m in all
```

Only entries written as clock times have a place in the day, so amounts such as `1h30m` are left out, and the night between one day and the next isn't a gap. An entry inside a longer one, such as a call taken in the middle of a workshop, doesn't end the longer one: `09:00-12:00` and `10:00-10:30` leave no gap before 12:00. `--at-least 15m` leaves out anything shorter.

Use `-` as the timesheet to read standard input.

## Installing

```
cargo install --path crates/hourline-cli
```

The CSV output is the `csv` feature, on by default. `--no-default-features` builds without it.

## How the source is laid out

hourline is a cargo workspace of three crates, each built on the one before:

| Crate | What it does |
| --- | --- |
| `crates/hourline-core` | Reads timesheets. `Date`, `Weekday`, `TimeOfDay`, `Duration`, `Project`, `Entry`, `Timesheet`, `Filter` and the parse errors. Knows nothing about reports. |
| `crates/hourline-report` | Groups and totals a `Timesheet` (`Report`, `ReportOptions`, `Grouping`, `Rounding`) and renders a report as text, Markdown or CSV (`Format`). |
| `crates/hourline-cli` | The `hourline` command: reading the command line, the periods such as `--this-week`, and running each command. `main.rs` is a thin wrapper around the library's `run`, so the command can be tested without starting a process. |

The package at the root of the workspace isn't published. It holds the end-to-end tests in `tests/`, which drive all three crates together. `samples/` has a timesheet to try the commands on.

Inside each crate there is one module per type or job (`date.rs`, `duration.rs`, `grouping.rs`, `render/text.rs` and so on), with its unit tests at the bottom of the file. `cargo doc --workspace --no-deps --open` builds the API documentation for all three.

## Building and testing

```
cargo build
cargo test --workspace
```

`cargo test` on its own runs only the root package's end-to-end tests; `--workspace` adds each crate's unit tests and doc tests.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Changes are listed in [CHANGELOG.md](CHANGELOG.md).

hourline is dual-licensed under MIT or Apache-2.0, at your option.
