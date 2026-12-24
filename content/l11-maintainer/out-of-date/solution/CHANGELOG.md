# Changelog

All notable changes to hourline are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
uses semantic versioning. The three crates are released together, with one
version number.

## [Unreleased]

### Added

- `hourline total` says what `--project` and `--tag` limited it to, as in `25h 15m for acme`, so a total pasted into an invoice says whose it is (#156).
- `hourline total` gives the time in decimal hours as well, as in `46h 45m (46.75 hours)`, ready for an invoice (#152).

### Deprecated

- `Duration::decimal` in `hourline-core` is now `Duration::decimal_hours`, a name that says what it gives you. The old name still works, with a warning, and goes in a later release (#157).

### Fixed

- Weekly reports run from Monday to Sunday, as the README says. They used to start on Sunday, so a Sunday's time was counted in the following week and every heading named a Sunday (#121).
- `--this-week` and `--last-week` on a Sunday are the week that Sunday ends. They used to be the week after (#121).

## [0.4.0] - 2026-10-05

### Added

- `hourline check` lists entries whose clock times overlap on the same day, and fails when it finds any, so it can stop a script or a pre-commit hook (#88).
- `--then-by` groups each group of a report again, as in `--by week --then-by project` (#92).
- Markdown output, with `--format markdown` (#95).

### Changed

- Reports list projects alphabetically by client, so a project with no client, such as `internal`, sits among the clients instead of before all of them (#93).
- CSV output is now the `csv` feature of `hourline-report` and `hourline-cli`, on by default (#90).

### Fixed

- A timesheet that starts with a byte-order mark, as some Windows editors save them, is read as usual. It used to fail on line 1 with "this entry has no date line above it" (#99).

## [0.3.1] - 2026-08-17

### Fixed

- `--round-up` no longer adds a step to an entry that is already a whole number of steps, such as 30 minutes rounded up to 15 (#80).

## [0.3.0] - 2026-07-27

### Added

- `--this-week`, `--last-week`, `--this-month` and `--last-month`, counted from today (#71).
- `--by tag`, with entries that have no tags in a group of their own (#66).

### Changed

- hourline is now three crates: `hourline-core` reads timesheets, `hourline-report` builds reports and `hourline-cli` is the command. Code that used the old `hourline` crate uses `hourline-core` and `hourline-report` instead (#64).

## [0.2.0] - 2026-06-08

### Added

- Durations written as `1:30` and `1.5h`, as well as `1h30m` (#41).
- `--round` and `--round-up` (#45).

## [0.1.0] - 2026-05-04

The first release: reading timesheets, and `hourline report` by day, week, month, client and project.
