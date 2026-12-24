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
hourline invoice --project <client> [options] <timesheet>...
                                           a client's time, for Tallowbook
hourline help                              every option
```

`check` exits with status 1 when it finds overlapping entries or a mistake, and 2 when the command line is wrong, so it can stop a script or a pre-commit hook.

`report` groups `--by` day, week, month, client, project (the default) or tag, and `--then-by` a second of those inside each group. Weeks run from Monday to Sunday, as in ISO 8601. Output is a text table, or `--format markdown` or `--format csv` (minutes and decimal hours, for a spreadsheet):

```
$ hourline report --by client --format csv samples/november.hours
client,minutes,hours
acme,1515,25.25
bramble,1005,16.75
internal,285,4.75
```

`--this-week`, `--last-week`, `--this-month` and `--last-month` limit a report to those dates, counted from today (a week is Monday to Sunday, and `--this-week` on a Sunday is the week that ends that day); `--from` and `--to` take dates of your choosing. `--project acme` keeps one client's projects, and `--tag review` one tag's entries. `--round 15m` rounds each entry to the nearest quarter of an hour, and `--round-up 6m` rounds each one up to tenths of an hour. Rounding is per entry, as most invoicing works: two 10-minute calls rounded up to the quarter hour are 30 minutes, not 15.

Use `-` as the timesheet to read standard input.

`invoice` turns one client's time into an import file for Tallowbook, the invoicing service, with a line for each project in decimal hours. Upload it on Tallowbook's Imports page to get a draft invoice:

```
$ hourline invoice --project acme samples/november.hours
tallowbook-import 1
key <the key hourline was built with>
client acme
from 2026-11-02
to 2026-11-11
line acme/app 15.75
line acme/website 9.50
total 25.25
```

It takes the same `--from`, `--to`, `--last-month` and `--round` options as `report`. The key comes from `TALLOWBOOK_KEY` when hourline is built, so build it with yours:

```
TALLOWBOOK_KEY=<your key> cargo install --path crates/hourline-cli
```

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
