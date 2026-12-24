# Add `hourline gaps`: the time between entries

## What changed

A new command, `hourline gaps`, lists the time on each day that falls between two entries written as clock times and has nothing logged against it. Each gap is shown with its date, its times, how long it is and the lines of the timesheet either side, and the last line says how many gaps there are and what they add up to. `--at-least 30m` leaves out anything shorter, so a minute here and there doesn't bury the lunch you forgot to write down.

Entries that touch leave no gap, the night between one day and the next isn't a gap, and an entry inside a longer one, such as a call in the middle of a workshop, doesn't end the longer one. Amounts such as `1h30m` have no place in the day, so they are left out. A timesheet with no clock times at all has no gaps, rather than stopping the command.

For people using the crates, `Timesheet::gaps` returns the gaps as an iterator, and each `Gap` borrows its two entries from the timesheet, as `Overlap` does.

## Why

People who keep their time as clock spans lose time when they forget to write an entry down, and they only find out when the week's total comes up short. Issue #78 asked for a way to see the untracked time in a day, so that it can be filled in before the timesheet goes off.

## How it was tested

`cargo test --workspace` passes. `tests/gaps.rs` runs the command end to end: gaps between entries, entries that touch, `--at-least`, amounts in the day, a timesheet of amounts only, two days in a row and a bad value for `--at-least`, which is a usage error with exit code 2. The unit tests in `hourline-core` cover an entry inside a longer one. I also ran `hourline gaps` on `samples/november.hours`, and the README's example is its output. `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all --check` are clean.

Closes #78
