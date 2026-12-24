# Pull request #171: cli: Add `hourline tags` (#167)

Exported from the tracker on 2026-12-21. The log of each failing job is in `ci-logs/`.

- **Branch:** `tags` into `main`, opened by you on 2026-12-19
- **Linked issue:** #167
- **Files changed:** `CHANGELOG.md`, `Cargo.toml`, `README.md`, `crates/hourline-cli/src/args.rs`, `crates/hourline-cli/src/commands.rs`, `crates/hourline-cli/tests/tags.rs`, `crates/hourline-report/src/lib.rs`, `crates/hourline-report/src/tags.rs`

## Checks

| Job | Result | Log |
| --- | --- | --- |
| Lint | failing | `ci-logs/lint.log` |
| Test (ubuntu-latest) | failing | `ci-logs/test-ubuntu-latest.log` |
| Test (macos-latest) | failing | `ci-logs/test-macos-latest.log` |
| Test (windows-latest) | failing, on the same two tests as the other two | not exported |
| Feature matrix | failing | `ci-logs/features.log` |
| Minimum supported Rust version | failing | `ci-logs/msrv.log` |

Four jobs, six runs: the test job runs once on each of three systems. Merging is blocked until every check passes.

## Description

### What changed

A new command, `hourline tags`, that lists every tag in the timesheets with how many entries have it and the time they add up to. It takes `--format` like `report`. The counting is `tag_totals` in `hourline-report`, so other tools can use it too.

### Why

#167: a misspelt tag on one entry is easy to miss in `report --by tag`, and it ends up on an invoice.

### How it was tested

`cargo test` passes. I added `crates/hourline-cli/tests/tags.rs` with two tests, and ran `hourline tags` on my own timesheets for the last three months, in all three formats.

Closes #167

## The issue: #167 Which tags have I used?

> Opened by **hcarrow** on 2026-11-30. Labels: `enhancement`, `help wanted`.
>
> I tag my entries so that I can split an invoice between a client's projects, and last month `#reveiw` went out as a line of its own. Could hourline list the tags it has seen? A typo would stand out at once.
>
> **tbirchwood** on 2026-12-02: `report --by tag` gives the time but not how many entries, and one stray entry hides among the totals. A `tags` command with a count and the time, in alphabetical order, taking `--format` as `report` does. Open to anyone.

## Conversation

**nashdown** commented on 2026-12-20

> Thanks for picking this up, the command is just what #167 asked for. I can't review it while CI is red, though, and it's red on four jobs. Each one's log is linked above.
>
> How we fix a red build, since it's your first one here: we fix what the job found, not the job. No `#[allow]`, no `#[ignore]`, no deleted or weakened tests, no `continue-on-error`, nothing taken out of the workflow, and no settings changed to make a warning go away. If you think a job is wrong, say so here and we'll talk about it, but I'd be surprised: all four were green on `main` this morning.
>
> One more thing while you're in `ci.yml`. CONTRIBUTING.md lists the commands CI runs, and I noticed that one of them has no job. Would you add it? Run it yourself first: a check nobody has run for a while usually finds something.
