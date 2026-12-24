# callers

Copies of two crates that other people have built on `hourline-core`, kept here with their authors' agreement so that every change to hourline is built against real code that uses it.

| Crate | Author | What it does | From |
| --- | --- | --- | --- |
| `billsmith` | ovarga | Turns a client's month of timesheets into invoice lines. Builds `Filter` with a struct literal, matches every variant of `Logged`, implements `Select`, and passes a `Vec<Entry>` to `Timesheet::from_entries`. | `git.example.org/ovarga/billsmith`, 0.7.2 |
| `weekboard` | gquayle | The hours on each day of a week, for a dashboard. Builds `Filter` with `..` from another one, takes one apart with a pattern, and matches every `Weekday`. | `git.example.org/gquayle/weekboard`, 0.3.0 |

They aren't members of the workspace, so `cargo clippy --workspace` and `cargo fmt --all` leave them alone: their lints and their style are their authors' business. The root package has them as dev-dependencies, so `cargo test` at the root builds both against the workspace's `hourline-core`, and the tests in `tests/` call them and check their answers.

**Don't change anything in here.** These files are other people's code. Their own repositories depend on `hourline-core = "0.4"`, so when we release 0.4.1 they get it on their next `cargo update`, with no change on their side. If a change to hourline only builds once something here is edited, it would break their builds too, and it isn't a change we can make in a minor release (CONTRIBUTING.md, rule 6).

To pick up a new release of one of them, copy it in whole, in a commit of its own.
