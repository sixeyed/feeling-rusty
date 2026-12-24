You're back on `hourline`, the plain-text timesheet tool, and issue #131 is yours: a client's total that was right in the 0.4.0 release is wrong on `main`. This time the repository in your workspace has its real history. The tag `v0.4.0` is the release, and `main` is forty-nine commits later. `ISSUE.md` holds the report and its comments (it's in every commit of the history, so it stays put while you move around in it), `README.md` says how the source is laid out, and `CONTRIBUTING.md` says what a pull request needs. Nobody knows which of the forty-nine commits broke it. Finding out is the job, and git can do most of the searching for you.

<!-- stage: core -->
Before you can search for the commit that broke something, you need a test that can tell a good commit from a bad one. Write the report in `ISSUE.md` as that test.

Create `tests/repro.rs` with at least one `#[test]` that:

- **fails on `main`**, with a failed assertion, because the total is wrong there;
- **passes on `v0.4.0`**, where the total was right;
- **builds on both.** It's going to run on old commits, so it can only use what the crates had in 0.4.0. Drive the command the way the project's own end-to-end tests in `tests/cli.rs` do, through `hourline_cli::run` and `Io`, with the timesheet as standard input (`-`). Something like this, on a different timesheet:

  ```rust
  let mut stdin = "2026-11-02\n1h internal Planning\n".as_bytes();
  let mut stdout = Vec::new();
  let mut io = Io { stdin: &mut stdin, stdout: &mut stdout, today: "2026-11-04".parse()? };
  run(&["total", "-"], &mut io)?;
  assert_eq!(String::from_utf8(stdout)?, "1h 00m\n");
  ```

The tests in `tests/core.rs` check exactly that. Each one exports a commit with `git archive` into a scratch folder in the build directory, copies your `tests/repro.rs` in, and runs `cargo test --test repro` there: on `v0.4.0` it must pass, and on `main` as you found it it must fail with a failed test, not a build error. Your working tree isn't touched, and a failure says which of the two went wrong.

You can try the old end yourself. `git switch --detach v0.4.0` puts the release's files in your working tree (`HEAD is now at 390f07f Import hourline 0.4.0 from the old repository`), and `git switch main` brings `main` back. Your `tests/repro.rs` stays where it is through both, because git leaves files it doesn't track alone.

Two things to keep for later:

- **Don't commit `tests/repro.rs` yet.** If `main` tracks it and an older commit doesn't, checking out the older commit deletes it from your working tree until you come back.
- **Run only your own test while you move around the history:** `cargo test --test repro`. The challenge's test files (`tests/core.rs` and those still to come) are written against `main`, may not build on older commits, and are ignored by git, so they stay in place whatever you check out. That's also why `git clean -fdx` is a bad idea here: it deletes ignored files, and those are among them.

<!-- stage: stretch1 -->
Now let git find the commit. `git bisect` does a binary search through the history: you name a bad commit and a good one, it checks out the commit halfway between, you say whether that one is good or bad, and it halves again. Forty-nine commits take about six steps.

The commands, on any repository:

```
$ git bisect start            # begin a session
$ git bisect bad              # the commit checked out now is bad
$ git bisect good v1.2.0      # this one was good
Bisecting: 19 revisions left to test after this (roughly 4 steps)
[3f2a9c...] parser: Accept empty lines (#212)
$ cargo test --test mytest    # try it, then say what you saw
$ git bisect good             # or: git bisect bad
...
$ git bisect log              # what you've said so far
$ git bisect reset            # end the session, back where you started
```

`git bisect start <bad> <good>` does the first three in one go. While a session is open, git has checked out a commit rather than a branch, so `git status` says `HEAD detached at 3f2a9c` and `You are currently bisecting, started from branch 'main'`. That's expected. Don't commit while you're there.

You don't have to say good or bad yourself. `git bisect run <command>` runs the command on each commit it checks out and reads its exit code: 0 means good, 1 to 127 means bad (except 125, which comes in the last stage), and anything else stops the search. `cargo test` exits with 0 when every test passes and 101 when one fails, which is exactly what it needs:

```
$ git bisect start main v0.4.0
$ git bisect run cargo test --test repro
```

It ends with `<hash> is the first bad commit`, that commit's details, and `bisect found first bad commit`. Run `git bisect reset` afterwards: until you do, your working tree is an old commit, and the runner's checks run on whatever is checked out, so some of them may show red for a while.

Write the number at the end of the first bad commit's subject line in `COMMIT.txt`, next to `Cargo.toml`, digits only: for `parser: Accept empty lines (#212)` that's `212`, not `#212` and not the hash.

<!-- stage: stretch2 -->
You know which commit broke it. The obvious fix is `git revert <commit>`, which makes a new commit that undoes it. Don't. Read the commit first (`git show <commit>`, and its line in `CHANGELOG.md`): it was made for a reason, and the reason is still wanted. `CONTRIBUTING.md` rule 1 applies: fix it where the mistake is. Fix forward, in a new change on `main` that puts right only what's wrong.

The tests in `tests/stretch2.rs` check that:

- the reporter's `--project acme` total is right again, and so is the other client's;
- a client's name matches that client's projects, not others whose names start the same way, nor a project without a client whose name starts the same way;
- a full `client/project` pattern still matches only that project;
- what else the breaking commit did still works, so a revert fails here.

And the stage runs your `tests/repro.rs` as a regression test, for real: against the repository as you found it, where it must fail, and against your fix, where it must pass. Run `cargo test --workspace` as well; the crates' own tests must still pass.

When you're done, commit the fix and `tests/repro.rs` together, with a subject in the project's form and a line in the changelog for the fix, as `CONTRIBUTING.md` asks. The checks don't look at your commits or the changelog. If `git commit` says it doesn't know who you are, tell it with `git config user.name "Your Name"` and `git config user.email you@example.com`.

<!-- stage: stretch3 -->
The second comment on the issue says `main` has also become slow at reading timesheets. The output is still right, so the test has to measure the work done instead. Not by timing it: a timed test passes or fails with the speed of the machine. Count something instead. The reporter's `strace` counted `read` calls, and you can do the same in a test, because `Io::stdin` takes anything that implements `Read`. Write a reader that counts how often it's called, give it a timesheet of a few thousand lines, and assert that the count is small. Here is the same idea for output, counting calls to `write`:

```rust
struct CountingWriter {
    bytes: Vec<u8>,
    writes: usize,
}

impl Write for CountingWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        self.bytes.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
```

Put your test in a file of your own, such as `tests/slow.rs`, and check that it passes on `v0.4.0` and fails on `main`. Then bisect for it, from `v0.4.0` to `main` as you found it, not `main` now. Your own commits aren't suspects, so leave them out: the old tip is `ba0d95a`, the last commit below yours in `git log --oneline`, and `git bisect start ba0d95a v0.4.0` names it as the bad end.

On the way, you'll find that two commits don't build, as happens in real histories. On those, `cargo test` stops with `error[E0583]: file not found for module` or `error[E0432]: unresolved import` and then `error: could not compile`, and exits with 101: the same code as a failing test, so `git bisect run cargo test ...` counts a commit that doesn't build as bad, and the answer it gives is wrong. A commit that can't be tested has to be skipped:

- by hand, `git bisect skip` instead of `good` or `bad`, and git picks a commit near it to test instead;
- with `git bisect run`, a script that exits with 125 when the code doesn't build, and runs your test when it does. Make it executable (`chmod +x`) and keep it outside `tests/`.

Here are both on a project that builds with `make`, nothing to do with this one:

```
$ git bisect skip             # this commit can't be tested
Bisecting: 7 revisions left to test after this (roughly 3 steps)
[8d41e07...] parser: Read tabs as spaces (#215)
```

```sh
#!/bin/sh
# check.sh: skip a commit that doesn't build, otherwise let the test decide.
make build || exit 125
make test
```

```
$ git bisect run ./check.sh
```

If the commits git couldn't test sit right next to the change, a bisect can end with `There are only 'skip'ped commits left to test.` and `The first bad commit could be any of:` followed by a list. This one ends with one answer.

Write the number at the end of the first slow commit's subject line in `SLOW_COMMIT.txt`, digits only. You don't need to fix it. The check reads only that file: it can't see how you got there, so the bisect, the counting test and the skipping are yours to do properly. When you've finished, `git bisect reset`, and check that `git status` shows `main` again.
