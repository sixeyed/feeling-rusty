<!-- stage: core -->
Start by seeing what you're rebasing onto. `git log --oneline decimal-total..main` lists three commits, and the first of them, #156, rewrote `total` to say what the total is for. Your first commit changed the same function, so that's where the rebase stops:

```
$ git rebase main
CONFLICT (content): Merge conflict in crates/hourline-cli/src/commands.rs
error: could not apply 7b261d3... cli: Give hourline total in decimal hours too (#152)
```

The conflict covers the whole of `total`. The top half, `HEAD`, is #156's version, which builds the line in a `String` called `line` and appends to it; the bottom half is yours, which formats `time` and matches on the range. The `writeln!(io.stdout, "{line}")?;` just after the markers is #156's too: it's past the point where the two versions differ, so git left it outside them. That's why taking the bottom half alone doesn't build: `line` no longer exists. Keep the top half and give it your change, the hours, in its first line (and say so in the doc comment):

```rust
/// `hourline total`: the total, in hours and minutes and then in decimal
/// hours, what `--project` and `--tag` limited it to, and the dates it
/// covers when a period was given.
fn total(args: &ReportArgs, io: &mut Io<'_>) -> Result<(), CliError> {
    let sheet = load_all(&args.files, io)?;
    let report = Report::build(&sheet, &options(args, io));
    let mut line = format!("{} ({} hours)", report.total, report.total.decimal());
```

The rest of the function is #156's as it was. Then:

```
$ git add crates/hourline-cli/src/commands.rs
$ GIT_EDITOR=true git rebase --continue
CONFLICT (content): Merge conflict in CHANGELOG.md
```

Your third commit adds a changelog bullet under `### Added`, and on `main` #156 has added one too, with a `### Deprecated` section after it from #157. Keeping both halves as they are would leave your bullet under Deprecated, so move it up, after #156's:

```markdown
### Added

- `hourline total` says what `--project` and `--tag` limited it to, ... (#156).
- `hourline total` gives the time in decimal hours as well, ... (#152).

### Deprecated
```

`git add CHANGELOG.md` and `GIT_EDITOR=true git rebase --continue` once more, and git replays the last commit and says `Successfully rebased and updated refs/heads/decimal-total.` Your test files merged without help: #156 added a test in the middle of `tests/cli.rs` and yours went at the end.

`git range-diff main 285af42 HEAD` is a good last look: it pairs each old commit with its new one and shows only how their diffs differ, which here is just the conflict you resolved.

<!-- stage: stretch1 -->
The rebase went through and the tests pass, but CI's lint job wouldn't. Its clippy runs with warnings as errors, and cargo has a warning for you:

```
warning: use of deprecated method `hourline_core::Duration::decimal`: renamed to `decimal_hours`, which says what it gives you
  --> crates/hourline-cli/src/commands.rs:46:72
```

#157 renamed `Duration::decimal` to `decimal_hours` and left the old name as a deprecated method that calls the new one, which is CONTRIBUTING.md's rule for renaming something public. So your code still compiles and still works. Git couldn't see a conflict, because #157 didn't touch any line you changed: it changed a function you call. This is a semantic conflict, and only building and testing after a rebase finds one.

The fix is `decimal_hours()` in place of `decimal()`. The question is where it goes. As a new commit on top, the branch ends up right, but your first commit, as it'll be on `main`, still fails CI's lint, and so do the three after it. It belongs in the commit that wrote the call:

```
$ git log --oneline main..HEAD
...
881d2d1 cli: Give hourline total in decimal hours too (#152)
$ git commit -a --fixup=881d2d1
$ GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash main
Successfully rebased and updated refs/heads/decimal-total.
```

Your hashes will be different from these: a commit's hash covers its committer and the time it was made. `--autosquash` moves the `fixup!` commit up under the one it names and marks it `fixup`, so it's folded in, and the commits after it are replayed on the fixed one. You could also make the change while resolving the conflict in the core stage, when you were in that commit anyway, and that's better still. What you shouldn't do is silence the warning with `#[allow(deprecated)]`: the deprecation is #157's way of telling you, and the old name is going.

<!-- stage: stretch2 -->
If you rebased, this stage asks for nothing new, and it's here to show what the rebase gave you, and what other routes would have cost. `git log --oneline --graph main..HEAD` draws one straight line, and the commits sit on top of `20a6b5b`.

A merge would have got the code there too. `git merge main` makes the same conflicts for you to resolve, then a merge commit with two parents, and the core stage passes. But the branch then forks and joins, every later commit has to be read alongside the merge, and CONTRIBUTING.md asks for a linear history. Rebasing after merging doesn't straighten it out on its own, either: git drops the merge commit and replays your commits again, conflicts included.

The other check is who wrote the commits. Every commit has two people on it, the author and the committer, and `git log --format="%h %an / %cn: %s" main..HEAD` shows both:

```
74adbb9 Jo Fairley / Rusty learner: docs: Say that hourline total gives decimal hours (#152)
```

The author is whoever wrote the change, Jo, and stays the same through a rebase, a fixup or a reword. The committer is whoever made this copy of the commit, which is you, under whatever name your git has. That's how the check tells moved commits from new ones: copying the files into a fresh commit, `git reset --soft main` and recommitting, or `git merge --squash`, all leave the code right and make you the author.

If something here fails, the test's message says which, and `git reflog` has the hash of every commit `HEAD` has been on, so you can go back to `285af42` and rebase again.

<!-- stage: stretch3 -->
Now the branch has four commits, two of which are fix-ups. On `main` they'd be commits that do half a job each: "fix typo" changes a comment in a test the commit before it added, and "address review comments" finishes a README sentence from the commit before it. Each belongs inside that commit.

`git rebase -i main` opens the list:

```
pick 51e8019 cli: Give hourline total in decimal hours too (#152)
pick 6e4d88a fix typo
pick 74adbb9 docs: Say that hourline total gives decimal hours (#152)
pick 6154bd3 address review comments
```

Each fix-up is already right below the commit it fixes, so change those two `pick`s to `fixup`, save and close:

```
pick 51e8019 cli: Give hourline total in decimal hours too (#152)
fixup 6e4d88a fix typo
pick 74adbb9 docs: Say that hourline total gives decimal hours (#152)
fixup 6154bd3 address review comments
```

Or, without an editor:

```
$ GIT_SEQUENCE_EDITOR="sed -i.bak -e '/ fix typo$/s/^pick/fixup/' -e '/ address review comments$/s/^pick/fixup/'" git rebase -i main
Successfully rebased and updated refs/heads/decimal-total.
```

That leaves two commits, each with its own subject in the project's form, each still Jo's, and each building on its own. `squash` would have worked too, but asks you for a message, and there's nothing to add: the fix-ups' messages say nothing worth keeping.

Two shortcuts don't get there. `git commit --amend` changes only the last commit, so it can fold "address review comments" into a new version of itself, but it can't reach "fix typo", two commits down. And rewording the fix-ups into proper subjects leaves them as separate commits, which the check finds by what they change, not by what they're called.

With a remote, this is when you'd push, once, with `git push --force-with-lease`, so that the pull request shows the two commits a maintainer can rebase onto `main` as they are.
