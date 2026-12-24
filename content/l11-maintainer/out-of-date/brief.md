You're back on `hourline`, the plain-text timesheet tool, as Jo Fairley (`jfairley` on the tracker). In November you opened pull request #152: `hourline total` gives the time in decimal hours as well. Tom reviewed it, you made his changes, he was happy, and then it waited, and meanwhile three other pull requests went into `main`. Now it conflicts. `REVIEW.md` holds the pull request's page, with what the maintainers want you to do (it's in every commit of the history, so it stays put while you rebase), `README.md` says how the source is laid out, and `CONTRIBUTING.md` says what a pull request needs.

The workspace is the repository with its real history. Your branch, `decimal-total`, is checked out, with your four commits on it, and `main` is the project's branch as it is now. Everything is local: there's no remote, so there's nothing to fetch. In a real project you'd run `git fetch` first and rebase onto `origin/main`, the remote's copy; here `main` already is that copy.

A word before you start: whatever you do to the history can be undone. `git rebase --abort` stops a rebase part way and puts the branch back as it was, and `git reflog` lists every commit `HEAD` has pointed at, so a branch you've rewritten can be found again (`git reset --hard <hash>` puts it back). What can't be undone is losing work that was never committed: `git reset --hard` throws away uncommitted changes. Take care with `git clean` too. `git clean -f` deletes untracked files, and with `-x` it deletes ignored files as well, which here means the challenge's own tests and what cargo made (`Cargo.lock`, and `target/` if you've built in the workspace). The app puts the tests back at the next check, but there's no need for `-x`: `rm` a stray file, or run `git clean -n` first to see what `git clean -f` would delete.

<!-- stage: core -->
Bring `main`'s changes into your branch, so that both changes to `hourline total` survive: yours, the decimal hours, and #156's, which says what `--project` and `--tag` limited the total to. As Nia's comment in `REVIEW.md` asks, and your description shows, the hours come in brackets straight after the time, then what the total is for, then the dates:

```
$ hourline total --project acme --tag design --last-week week.hours
1h 20m (1.33 hours) for acme tagged #design from Mon 2 Nov 2026 to Sun 8 Nov 2026
```

The tests in `tests/core.rs` run `hourline total` with each of `main`'s new options and yours, and expect one line, in that order. They also check that the changelog's Unreleased section keeps every bullet from both sides, with each `###` heading once (Keep a Changelog has one `### Added` for a release, however many changes it adds), and that nothing is left half done: no rebase or merge still in progress, no conflict markers in any file.

**See where you are first.** `git log --oneline --graph --all` draws every branch, and `git log --oneline decimal-total..main` lists what `main` has that your branch hasn't. On any repository the picture looks like this, a branch `fix-links` that forked from `main` before `main` moved on:

```
$ git log --oneline --graph --all
* 9c21e4a site: Add a search box (#87)
| * 51d07b3 site: Fix the broken links on the about page (#86)
|/
* 0a7f3c2 site: Move the images to assets/ (#85)
```

**Rebase.** `git rebase main`, run on your branch, sets your commits aside, moves the branch to the tip of `main`, and replays your commits on top one at a time, oldest first, as new commits with the same messages, authors and author dates. Afterwards `fix-links` above would be one commit sitting on `9c21e4a`. When a commit can't be replayed without help, git stops. Here it stops at your first commit:

```
$ git rebase main
Auto-merging crates/hourline-cli/src/commands.rs
CONFLICT (content): Merge conflict in crates/hourline-cli/src/commands.rs
Auto-merging tests/cli.rs
error: could not apply 3ceba28... cli: Give hourline total in decimal hours too (#152)
hint: Resolve all conflicts manually, mark them as resolved with
hint: "git add/rm <conflicted_files>", then run "git rebase --continue".
hint: You can instead skip this commit: run "git rebase --skip".
hint: To abort and get back to the state before "git rebase", run "git rebase --abort".
```

(Your git may add a hint or two after these, and a `Could not apply` line.) `git status` says where the rebase has got to: `interactive rebase in progress; onto 686aca8` (it says "interactive" even for a plain `git rebase`), `You are currently rebasing branch 'decimal-total' on '686aca8'.`, and under `Unmerged paths:` each file still to resolve, marked `both modified:`. While a rebase is under way `HEAD` isn't on a branch (`git branch` shows `(no branch, rebasing decimal-total)`), so don't switch branches until it's finished.

**Resolve the conflict.** In the file, git has put both versions where they clash, between marker lines:

```
<<<<<<< HEAD
the version from main, with your commits so far replayed on it
=======
the version from the commit being replayed
>>>>>>> 3ceba28 (cli: Give hourline total in decimal hours too (#152))
```

During a rebase, *ours* (`HEAD`, the top half) is `main` with your commits so far, and *theirs* (the bottom half) is your commit being replayed: the other way round from a merge, where *ours* is your branch and *theirs* is what you're merging in. So `git checkout --ours <file>` keeps `main`'s version and drops your change, and `git checkout --theirs <file>` keeps yours and drops `main`'s, in the whole file, not only in the conflict. Neither is what you want here, and nor is keeping both halves as they are and deleting the markers. Edit the conflict down to the one version that does both things, read the lines just after the markers too, delete the marker lines, and make sure it builds. `git diff` shows what's still unresolved, against both sides at once.

**Carry on.** `git add <file>` marks a file resolved, and `git rebase --continue` commits it and replays the next commit, which may stop with a conflict of its own (one more does, in `CHANGELOG.md`). `--continue` opens your editor with the commit's message; save and close it to keep the message. `GIT_EDITOR=true git rebase --continue` keeps it without opening anything, which you'll need if git has no editor, as in the container image, where it says `error: Terminal is dumb, but EDITOR unset` or `error: unable to start editor 'editor'` instead. When the last commit is replayed git says `Successfully rebased and updated refs/heads/decimal-total.`

If it all goes wrong, `git rebase --abort` puts the branch back as it was before you started.

While a conflict is unresolved, the files have markers in them and the crate doesn't build, so the checks show a build error from the conflicted file (often `error: this file contains an unclosed delimiter`) and no test runs. That's expected until you've resolved it. If git stops to say `*** Please tell me who you are.`, it needs a name for you as the committer: `git config user.name "Your Name"` and `git config user.email you@example.com` set one for this repository.

<!-- stage: stretch1 -->
Not every conflict is a conflict to git. Git merges text: if two changes touch different lines, it applies both and moves on. It knows nothing about what the code means, so a change on `main` can break a commit of yours that it replayed without a murmur. One of the three pull requests on `main` did that to your branch, and CI would show it, because its lint job runs clippy with warnings as errors (CONTRIBUTING.md lists the commands). Run them, and read what cargo says.

Then fix it **in the commit where it belongs**: the commit that brought in what's broken, not a new commit on top. A pull request is merged commit by commit, and each one should build and pass on its own: `git bisect` checks out commits one at a time, and a commit that doesn't build is one it can't judge (you met that in Issue #131). It's also the commit a reviewer reads to understand that change.

The tests in `tests/stretch1.rs` export each commit on your branch (`git log main..HEAD`) with `git archive` into a folder in the build directory and run `cargo check --workspace --all-targets` there with warnings as errors (`RUSTFLAGS="-D warnings"`), which fails on any warning cargo prints, so you see the same message for each commit that has it. Your working tree isn't touched, and what you haven't committed isn't seen. They also fail any commit that silences a lint with `#[allow(...)]` or `#[expect(...)]`, which CONTRIBUTING.md asks you not to do, and the stage runs clippy on your working tree, as CI does. They don't run each commit's tests, only build it.

The tool for putting a change into an earlier commit is a fix-up commit. `git commit --fixup=<commit>` commits what you've staged with the subject `fixup! ` and that commit's subject, and `git rebase -i --autosquash main` moves it up under the commit it names and folds it in, keeping that commit's message and author. On any project:

```
$ git log --oneline main..HEAD
e2a91c0 docs: Mention the dark theme (#88)
3d81f0a site: Add a dark theme (#88)
$ git commit -a --fixup=3d81f0a
[dark-theme 4b7d1aa] fixup! site: Add a dark theme (#88)
 1 file changed, 1 insertion(+), 1 deletion(-)
$ GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash main
Successfully rebased and updated refs/heads/dark-theme.
```

`git rebase -i` normally opens an editor on the list of commits it's about to replay (the next stage uses that). `GIT_SEQUENCE_EDITOR` is the command it runs on that list, and `:` is a shell command that does nothing, so the list `--autosquash` arranged is used as it is, with no editor needed.

The hashes change: every commit after the one you change is a new commit. Use `git log --oneline main..HEAD` to find the hash you need each time, not one you noted before the last rebase.

<!-- stage: stretch2 -->
CONTRIBUTING.md asks for a linear history: rebase, don't merge. A merge of `main` into your branch would have brought the same changes in, and the core stage's tests would have passed, but it leaves a merge commit on the branch and a history that forks and joins. The maintainers want each pull request to be a straight run of commits on top of `main`, which they can fast-forward onto it, read in order, and bisect without wandering into a merge.

The tests in `tests/stretch2.rs` run git in the workspace and check that:

- your branch, `decimal-total`, is checked out (not `main`, not another branch, not a detached `HEAD`);
- `main` is where the maintainers left it, `686aca8`: it's their branch, and rebasing `main` onto your branch by mistake moves it;
- `main` is part of your branch's history (`git merge-base --is-ancestor main HEAD`), so the branch is up to date;
- there are no merge commits on the branch (`git log --merges main..HEAD`);
- the commits are PR #152's own, moved rather than made again: each has Jo Fairley as its author. A rebase keeps each commit's author and makes you its committer, so it doesn't matter what name your git has for you. A plain `git commit` after `git reset --soft`, `git merge --squash` or copying the files over takes the name in your git configuration instead, and so does a commit of your own added on top: fold that into the commit it belongs with. That's as far as the check can see: `git commit -C <commit>` reuses another commit's message and author, so a commit made by hand that way passes, though it isn't what the maintainers asked for;
- everything is committed: `git status --porcelain` is empty. The challenge's test files and `target/` are ignored, so they never show there; a file of your own does, until you commit it or remove it. To remove one, `rm` it, or run `git clean -n` to see what `git clean -f` would delete and then run that. Leave out `-x`, which deletes ignored files too: here that means the challenge's tests (the app puts them back at the next check) and your build.

If you rebased in the core stage, most of this may already be green. Check the shape with `git log --oneline --graph main..HEAD`: one straight line of commits, no `|\`. And see the two names on each commit with `git log --format="%h %an / %cn: %s" main..HEAD`: the author, then the committer.

With a real remote there's one more step: the branch on the server still has the old commits, and a plain `git push` is refused, because your new commits don't build on them:

```
$ git push
To github.com:example/site.git
 ! [rejected]        fix-links -> fix-links (non-fast-forward)
error: failed to push some refs to 'github.com:example/site.git'
hint: Updates were rejected because the tip of your current branch is behind
hint: its remote counterpart. If you want to integrate the remote changes,
hint: use 'git pull' before pushing again.
hint: See the 'Note about fast-forwards' in 'git push --help' for details.
```

Don't take the hint: `git pull` would merge the old commits back into your branch, and you'd have both copies. `git push --force-with-lease` replaces the server's branch with yours, but only if it's still where you last saw it, so a commit someone else pushed to your branch in the meantime stops the push (`! [rejected] ... (stale info)`) instead of being thrown away. `git push --force` replaces it whatever is there, which is why you shouldn't use it. Here there's no remote, so `git push` only says `fatal: No configured push destination.`

<!-- stage: stretch3 -->
Your branch still has "fix typo" and "address review comments" on it, and `REVIEW.md` asks for them to go. They made sense while the pull request was being reviewed, but on `main` each would be a commit that does half a job, under a message that says nothing. Squash each into the commit it fixes, and leave every commit with a subject line in the project's form.

The tool is `git rebase -i main`, interactive rebase. Before replaying anything it opens your editor on a list of the commits, oldest first, one line each:

```
pick 3d81f0a site: Add a dark theme (#88)
pick 7b0c94e fix the colours
pick e2a91c0 docs: Mention the dark theme (#88)
```

(Newer versions of git put a `#` before each subject.) Change the word at the start of a line to say what to do with that commit, move lines to reorder the commits, save and close, and git does it from top to bottom:

- `pick`: keep it as it is;
- `fixup` (or `f`): fold it into the commit above it, keeping that commit's message;
- `squash` (or `s`): fold it into the commit above it, and open the editor to write one message for both;
- `reword` (or `r`): keep it, and open the editor to change its message;
- `edit` (or `e`): stop after it, so you can change it, then `git commit --amend` and `git rebase --continue`;
- `drop` (or `d`), or deleting the line: throw the commit away, changes and all.

A `fixup` goes straight under the commit it fixes; move its line there first if it isn't.

**Which editor?** Git uses `GIT_SEQUENCE_EDITOR` for the list if it's set, then `sequence.editor` in your configuration, and otherwise the same editor as for commit messages: `GIT_EDITOR`, then `core.editor` in your configuration, then the `VISUAL` and `EDITOR` variables, then a built-in default, usually `vi`. `GIT_EDITOR=nano git rebase -i main` uses nano for one command, and `git config --global core.editor "code --wait"` makes VS Code the editor for good (`--wait`, so git waits for you to close the file). The container image has no editor, so there `git rebase -i main` stops with `error: unable to start editor 'editor'` (or `error: Terminal is dumb, but EDITOR unset`) and changes nothing. Any command that changes a file in place will do instead, `sed` included; this one, on the example above, turns the second line's `pick` into `fixup` (it works with both GNU sed and the BSD sed on a Mac):

```
$ GIT_SEQUENCE_EDITOR="sed -i.bak -e '/ fix the colours$/s/^pick/fixup/'" git rebase -i main
```

The tests in `tests/stretch3.rs` read `git log main..HEAD` and check that:

- "fix typo" and "address review comments" aren't commits of their own any more, under those messages or any other (each commit's changes are compared with theirs, with `git patch-id`, so rewording one isn't enough), and no `fixup!` or `squash!` commit is waiting;
- what they did is still there: the typo is fixed and the README shows the command, so each was folded in, not dropped;
- every subject follows CONTRIBUTING.md: `area: What the commit does (#152)`, the area `core`, `report`, `cli`, `docs` or `ci`, a capital letter and a verb in the imperative, no full stop, within 72 characters, and ending with ` (#152)`, since every commit here is part of that pull request. The check knows the imperative only by its endings: it refuses a first word ending in `ed`, `ing` or a single `s` (`Added`, `Adding`, `Adds`), and the rest is yours to get right;
- every commit still has Jo Fairley as its author, as `git rebase -i` leaves it and a plain `git commit` wouldn't (as in stretch 2, a commit made with `git commit -C` keeps the author and gets past this);
- the branch is still `decimal-total`, on top of `main`, with no merge commits.

How many commits you leave is up to you. Two (the code, and the documentation) is what the branch was meant to be; one is fine too. The checks can't tell whether each fix-up went into the commit it belongs with, as long as it went into one of them, so that part is up to you.
