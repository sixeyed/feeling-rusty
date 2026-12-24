<!-- stage: core -->
Nia's comment in `REVIEW.md` asks for a rebase, not a merge. Before you start, look at what `main` has that your branch hasn't, and read what #156 did to the same command as yours.

---

`git rebase main` replays your four commits on `main` and stops twice, at `commands.rs` and at the changelog. In each conflict the top half (`HEAD`) is `main`'s version and the bottom half is your commit's. Neither half on its own is right, and nor are both.

---

In `commands.rs`, start from the top half, #156's version of `total`, which builds the line bit by bit, and put the decimal hours into the first piece of it. In `CHANGELOG.md`, your bullet goes under the `### Added` heading that's already there, with #156's. `git add` each file, then `GIT_EDITOR=true git rebase --continue`.

<!-- stage: stretch1 -->
Your branch builds and its tests pass, but run what CI runs, from CONTRIBUTING.md, and read every line cargo prints, warnings included.

---

#157 on `main` renamed something your first commit uses and left the old name behind, deprecated, so the code still compiles but with a warning, and CI's clippy turns warnings into errors. The fix is one word. The question is which commit it goes in.

---

The place is the first line you wrote in `total`, in `crates/hourline-cli/src/commands.rs`: it calls the name #157 deprecated, and the warning says what to call instead. The fix belongs in `cli: Give hourline total in decimal hours too (#152)`, the commit whose conflict you resolved, since that's the one that brought the call in; every commit after it builds on it, so one fix there mends them all.

<!-- stage: stretch2 -->
Look at the shape of the branch: `git log --oneline --graph main..HEAD`, then `git status`, then `git log --format="%h %an: %s" main..HEAD`. What would a maintainer see that they didn't ask for?

---

Each test's name says what it checks. If `main` has moved, you rebased the wrong branch, and `git reflog` shows where it was. If there's a merge commit, the rebase was done on top of a merge, or not done. If the author has changed, the commits were made again instead of moved.

---

If the only failure is `everything_is_committed`, commit what `git status` lists, or remove it (`rm`, or `git clean -n` and then `git clean -f`), and that's all. Only for a merge commit, a moved `main` or commits with another author do you need to start again: put `main` back with `git branch -f main 686aca8` (from your branch), put the branch back as it was at the start with `git reset --hard 443c83f` while `decimal-total` is checked out, and do the core stage's rebase again. `--hard` throws away anything uncommitted, so commit or save it first.

<!-- stage: stretch3 -->
Two commits on your branch don't say what they do, and each finishes the work of another commit. Which commit does each one belong in?

---

`git rebase -i main` lists your commits for you to edit. `fixup` folds a commit into the one above it and keeps that one's message. A plain `pick` with a better message isn't enough: the check compares what each commit changes.

---

"fix typo" belongs with `cli: Give hourline total in decimal hours too (#152)`, which wrote the typo in `tests/cli.rs`, and "address review comments" with `docs: Say that hourline total gives decimal hours (#152)`, whose README sentence Tom commented on. Each is already the line straight below its commit, so both lines change from `pick` to `fixup` and nothing moves. Without an editor, the brief's `sed` command does it with these two subjects.
