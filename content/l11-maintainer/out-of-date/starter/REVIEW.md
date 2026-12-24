# Pull request #152: Give `hourline total` in decimal hours too

Exported from the tracker on 2026-12-04.

- **Branch:** `decimal-total` into `main`, opened by you (`jfairley`) on 2026-11-17
- **Commits:** 4
- **Checks:** all passed on 2026-11-27 (lint, test on Linux, macOS and Windows, features, msrv), against `main` as it was then
- **Merging:** *This branch has conflicts that must be resolved.*

## Description

### What changed

`hourline total` prints the time in decimal hours as well, in brackets straight after the hours and minutes:

```
$ hourline total samples/november.hours
46h 45m (46.75 hours)
$ hourline total --last-week samples/november.hours
28h 15m (28.25 hours) from Mon 2 Nov 2026 to Sun 8 Nov 2026
```

### Why

Invoices and most timesheet systems want decimal hours. Until now the only way to get them was a Markdown or CSV report, and then finding the total in it. Part of the invoicing work in #97.

### How it was tested

Two new end-to-end tests in `tests/cli.rs`, one with a period, and the unit test of `total` in `commands.rs` updated. `cargo test --workspace`, clippy and rustfmt as CONTRIBUTING.md lists them, all clean.

## Conversation

**tbirchwood** reviewed on 2026-11-26

> The code's fine. Two things on the README: say what the decimal figure is for, and show the command and its output rather than describing it. People copy those.

**jfairley** on 2026-11-27

> Done in the last commit.

**tbirchwood** on 2026-11-27

> Thanks, that's everything from me. I'll merge it once I'm back next week.

**nashdown** on 2026-12-04

> Sorry this sat for a week. `main` has moved on since: three pull requests went in, and #156 changed `hourline total` too, so the branch conflicts now. Could you rebase it onto `main`? We keep a linear history and don't merge `main` into branches (CONTRIBUTING.md). Both changes need to survive: your decimal hours and #156's, with your hours straight after the time, as in your description.
>
> While you're in there, please squash "fix typo" and "address review comments" into the commits they fix, so that every commit on `main` says what it does in the project's form. Run CI's commands before you push; I'll merge when it's green.
