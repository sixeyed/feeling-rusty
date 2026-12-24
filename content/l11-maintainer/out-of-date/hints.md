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

The place is the `total` function your first commit changed, in `crates/hourline-cli/src/commands.rs`. Make the change, then `git commit -a --fixup=<that commit's hash>` and `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash main` fold it into that commit. Take the hash from `git log --oneline main..HEAD` as it is now.

<!-- stage: stretch2 -->
Look at the shape of the branch: `git log --oneline --graph main..HEAD`, then `git status`, then `git log --format="%h %an: %s" main..HEAD`. What would a maintainer see that they didn't ask for?

---

Each test's name says what it checks. If `main` has moved, you rebased the wrong branch, and `git reflog` shows where it was. If there's a merge commit, the rebase was done on top of a merge, or not done. If the author has changed, the commits were made again instead of moved.

---

Get back to the branch as it was at the start (`git reset --hard 285af42` while `decimal-total` is checked out, or `git branch -f decimal-total 285af42` from elsewhere), put `main` back with `git branch -f main 20a6b5b`, and do the core stage's rebase again from there. Commit or remove anything `git status` lists.

<!-- stage: stretch3 -->
Two commits on your branch don't say what they do, and each finishes the work of another commit. Which commit does each one belong in?

---

`git rebase -i main` lists your commits for you to edit. `fixup` folds a commit into the one above it and keeps that one's message. A plain `pick` with a better message isn't enough: the check compares what each commit changes.

---

"fix typo" belongs with the commit that wrote the typo, and "address review comments" with the commit whose README sentence the reviewer commented on: both lines say `fixup` straight below their commit. Without an editor, use the `sed` command from the brief with these two subjects. Then read every subject left against CONTRIBUTING.md.
