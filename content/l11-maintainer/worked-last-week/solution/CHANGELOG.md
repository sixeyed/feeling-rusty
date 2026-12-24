# Changelog

All notable changes to hourline are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
uses semantic versioning. The three crates are released together, with one
version number.

## [Unreleased]

### Added

- `--by` and `--then-by` take plural names as well, as in `--by weeks` (#130).
- `--dates FROM..TO`, for `--from` and `--to` at once (#135).
- For programs that use `hourline-core`: `Date::is_weekend` (#128), `Weekday::is_weekend` (#139), `Duration::from_hours_and_minutes` (#96), `Timesheet::tags` (#133) and `Filter::left_out_by` (#68).

### Changed

- `--project` or `--tag` given twice is refused. The last one given used to win, so `--project acme --project bramble` was a total for `bramble` alone (#67).
- `--project` with something that can't be a project, such as `--project acme/web/site`, is refused. It used to keep no entries at all, without a word (#79).
- Project names may have capital letters in them, and are read in lower case: `Acme/Website` in a timesheet is `acme/website`, and so is `--project ACME/website`. They used to be refused with "is not a project" (#86).
- Reports by project list a client's projects before a project with no client that has the same name: `acme/app` and `acme/website`, then `acme` (#62).
- `--round` and `--round-up` together are refused. The last one given used to win without a word (#61).
- `--project acme/`, as a shell's tab completion may write it, keeps every project of the client `acme`, as `--project acme` does. It used to be refused (#91).
- `-` given more than once is refused, as standard input can be read only once. The second `-` used to read as an empty timesheet (#74).
- A timesheet file is read into room set aside for all of it, rather than room that grows as it is read (#94).

### Fixed

- Weekly reports run from Monday to Sunday, as the README says. They used to start on Sunday, so a Sunday's time was counted in the following week and every heading named a Sunday (#121).
- `--this-week` and `--last-week` on a Sunday are the week that Sunday ends. They used to be the week after (#121).
- `--project acme` no longer counts the projects of other clients whose names start with `acme`, such as `acme-labs`, nor `--project int` a project called `internal` (#131).
- A timesheet that isn't UTF-8 is reported with the number of the line that isn't, rather than only "stream did not contain valid UTF-8" (#146).
- A timesheet named twice, as in `hourline total *.hours november.hours`, is counted once. Its time used to be counted twice (#83).
- A folder named as a timesheet is reported as a folder, rather than with "Is a directory (os error 21)" (#89).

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
