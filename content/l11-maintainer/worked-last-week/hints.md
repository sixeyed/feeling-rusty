<!-- stage: core -->
The report already has everything a test needs: an input, a command and the answer the reporter expected. What would your test assert, and what would it be given as input?

---

`tests/cli.rs` has a helper that runs the command on a string as standard input and gives back what it printed. Your test can do the same with the reporter's four-entry timesheet, passed as `-`, and the arguments from their command line. Everything it needs, `hourline_cli::run` and `Io`, was there in 0.4.0.

---

The place is a new file, `tests/repro.rs`, and the approach is to copy the reporter rather than the code: their cut-down timesheet is the input and their command line is the call, and what they expected, exactly as `total` prints it, is the assertion. Don't trust it until you've seen it fail on `main` and pass on `v0.4.0`.

<!-- stage: stretch1 -->
Your test already says good or bad. What's left is choosing the commits to try it on, and there's a tool that does the choosing for you.

---

`git bisect start main v0.4.0` opens the search with both ends named. `git bisect run` then takes a command and runs it on each commit it picks, reading its exit code as the answer, and `cargo test` already exits the way it wants.

---

The command you give `git bisect run` matters most: it must run your own test file and nothing written against `main`, or old commits fail for reasons that have nothing to do with the bug. The number you want is in the subject line of the commit the run names at the end, not in its hash.

<!-- stage: stretch2 -->
Before changing anything, read the whole of the commit you found. What did its author set out to do, and is that something the project still wants?

---

`git show` with the commit prints its message and its diff. The changelog line from the same commit says what users were promised. Only one part of the diff is wrong for the reporter's case: work out which input the new code treats differently from 0.4.0.

---

The change is in `hourline-core`'s `project.rs`, in `Project::matches`: compare how it handles a pattern with no `/` with what the doc comment above it says should match. Keep the rest of the commit as it is, and run `cargo test --workspace` and `cargo test --test repro` when you're done.

<!-- stage: stretch3 -->
You can't use the clock, but the reporter has already told you what grew when it got slow. Can your test count the same thing?

---

`Io::stdin` is a `&mut dyn Read`, so it can be your own type that implements `Read`, wrapping a byte slice and counting the calls to `read`. For the commits that don't build, `git bisect skip` and the exit code 125 are what tell git to leave a commit out rather than call it bad.

---

There are two places. The counting test goes in a file of its own under `tests/`, and its bound should sit well between the counts you see on `v0.4.0` and on `main`. The hard part is the commits that don't build, and the place for that is a small shell script beside `Cargo.toml`, not in `tests/`. Its job is to tell git which kind of failure happened: `cargo test` alone can't, because a build error and a failed test both come out as 101.
