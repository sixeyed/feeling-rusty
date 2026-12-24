You're back on `hourline`, the plain-text timesheet tool, as one of its maintainers now. Since October, `hourline invoice` has turned a client's time into an import file for Tallowbook, the invoicing service the project uses (#97). This morning Tallowbook's security team wrote to say that a key for the project's account is in the public repository. `ISSUE.md` is issue #180, with their message and the maintainers' comments; `README.md` says how the source is laid out and `CONTRIBUTING.md` what a change needs.

The workspace is the repository with its real history: `main` is checked out, `invoice-rounding` is a draft branch of Hal's that was never merged, and there are two tags, `v0.4.0` and `v0.5.0-beta.1`. There's no remote; everything here is local. Tallowbook and its keys are made up for this challenge: no key in it works anywhere, and its format (`TLWB-` and five groups of four capital letters and digits) belongs to no real service.

Before you start: rewriting history in stretch 1 is the kind of thing that can be undone right up until you choose to make it permanent, and the brief says where that point is. What can't be undone is uncommitted work you throw away, so commit before you rewrite anything.

<!-- stage: core -->
Find the key: where it went in, and when. Three answers, each in a file at the root of the workspace:

- `FILE.txt`: the file the key was first committed in, as its path from the top of the repository, the way `git log --stat` prints it (folders, `/`, the file's name).
- `COMMIT.txt`: the pull request number in the subject line of the commit that first added it, digits only, without the `#`.
- `REMOVED.txt`: `yes` or `no`. A later commit deleted that file from the repository. Did deleting it take the key out of the repository?

Your answer files are untracked, so keep them clear of `git clean`, which removes untracked files, or commit them. The app puts its own test files back at the next check, but it can't put back your answers.

The key isn't in any file you can open: it's in the history. Three commands look there.

**`git log -S<text>`** lists the commits that change how many times `<text>` appears: the ones that add it and the ones that take it out. `--all` looks on every branch and tag rather than only the one you're on, and `-p` shows each commit's changes. On another project, looking for a password in a settings file:

```
$ git log --all --oneline -S hunter2
4be01c9 Read the password from the environment
71d3a20 Add the settings file
```

So `71d3a20` added it, and `4be01c9` took it out of the file. `git show 71d3a20` shows that commit's whole change; `git show 71d3a20 -- settings.ini` only its change to one file.

**`git grep <text> $(git rev-list --all)`** searches every commit's files, not just their changes, and prints `<commit>:<path>:<line>` for each line that matches. It prints a line for every commit the file is in, so pipe it to `head`.

**`git log --all --oneline -- <path>`** lists the commits that touched one file, including the one that deleted it.

Tallowbook's message gives the key's first group, so search for `TLWB-` followed by that. Read the issue first: someone else is sure the key is gone.

<!-- stage: stretch1 -->
Deal with the key, in the right order. Rewriting the history takes it out of this repository, but the repository has been public since October: anyone who cloned or forked it, a CI cache, a search engine's copy, still has the key, and rewriting changes none of those. Only one step makes the leaked key useless, and it comes first. `FIRST.txt` says which of these you do first, as one word:

- `rewrite`: rewrite the history without the key;
- `revoke`: revoke the key at Tallowbook (the Keys page of the account's settings) and make a new one;
- `ignore`: add an ignore rule so the next one isn't committed;
- `announce`: tell everyone who has a copy of the repository to clone it again.

The checks can't see whether you've revoked anything. Tallowbook is made up, so here the answer stands for the step, and in real life it's the one that matters most.

**Then the code.** Since #176 the key comes from `option_env!("TALLOWBOOK_KEY")`, which reads the variable *when hourline is compiled* and puts its value in the binary, where anyone with the binary can read it. Read it when hourline runs instead, passed in the way `Io` already passes in the date, so tests can give their own:

```rust
pub struct Io<'a> {
    pub stdin: &'a mut dyn Read,
    pub stdout: &'a mut dyn Write,
    pub today: Date,
    /// Looks up an environment variable: `None` when it isn't set.
    pub env: &'a dyn Fn(&str) -> Option<String>,
}
```

`main.rs` passes `&|name| std::env::var(name).ok()`. `hourline invoice` takes the key from `TALLOWBOOK_KEY` through `io.env`, and when it isn't set, or is empty or only spaces, it fails with a `CliError` whose message names `TALLOWBOOK_KEY` and says how to set it, before it prints anything. The other commands don't need a key. A new field breaks every place that builds an `Io`, with ``error[E0063]: missing field `env` in initializer of `Io<'_>` ``: `tests/cli.rs`, `main.rs`, the doc test in `lib.rs` and the unit tests in `commands.rs`. The checks build only the first of those, so run `cargo test --workspace`, as CONTRIBUTING.md asks, to find the rest. A test's closure can be `&|_| None`. Two `source` checks look for the change: `crates/hourline-cli/src/invoice.rs` has no `option_env!` or `env!` in it, and `main.rs` calls `env::var`. Commit the change (`git commit -a -m "..."`; the answer files needn't be in the project's history).

**Then the history.** Every commit from the one that brought the key in onwards must be made again without it, on every branch and tag, with each commit's author, date and message kept and nothing before the key touched. With plain git the tool for that is `git filter-branch`. It replays each commit, runs a command of yours on it, and makes a new commit from the result, keeping its author, committer, dates and message. `--tree-filter '<command>'` runs the command in a folder holding that commit's files, and whatever the folder holds afterwards is the new commit: files the command adds go in, which is why the example removes `sed`'s backup files. `--tag-name-filter cat` moves each tag to the rewritten commit, and `-- --all` rewrites every branch and tag. On the settings-file project:

```
$ git filter-branch --tree-filter 'grep -rlF hunter2 . | while IFS= read -r f; do sed -i.bak "s/hunter2/***REMOVED***/g" "$f" && rm "$f.bak"; done' --tag-name-filter cat -- --all
```

That finds every file in each commit holding the text, replaces it, and works with GNU sed and the BSD sed on a Mac. A commit nothing changes in keeps its hash. First git prints this, and waits ten seconds for a Ctrl-C:

```
WARNING: git-filter-branch has a glut of gotchas generating mangled history
	 rewrites.  Hit Ctrl-C before proceeding to abort, then use an
	 alternative filtering tool such as 'git filter-repo'
	 (https://github.com/newren/git-filter-repo/) instead.  See the
	 filter-branch manual page for more details; to squelch this warning,
	 set FILTER_BRANCH_SQUELCH_WARNING=1.
Proceeding with filter-branch...
```

`git filter-repo` isn't installed here (the walkthrough says what it does); `FILTER_BRANCH_SQUELCH_WARNING=1 git filter-branch ...` skips the warning and the wait. At the end git lists each ref, as `Ref 'refs/heads/main' was rewritten`, or `WARNING: Ref 'refs/tags/v0.4.0' is unchanged` for one that needed nothing. With uncommitted changes it refuses: `Cannot rewrite branches: You have unstaged changes.`

**Then make it final.** filter-branch keeps every branch and tag as it was under `refs/original/`, so `git log --all -S...` still finds the key, and the reflogs (`git reflog`) still list the old commits. Once you're sure the rewrite is right, the manual's checklist for shrinking a repository gives the three steps, in this order: delete the backups, `git for-each-ref --format="%(refname)" refs/original/ | xargs -n 1 git update-ref -d`; expire the reflogs, `git reflog expire --expire=now --all`; and prune what nothing refers to, `git gc --prune=now`. This is the point of no return. A second `git filter-branch` before you delete the backups refuses with `A previous backup already exists in refs/original/` and `Force overwriting the backup with -f`.

The tests in `tests/stretch1_history.rs` run git in the workspace and check that no rewrite is half done (no rebase in progress, no `.git-rewrite` folder left by a filter-branch that stopped); that no branch, tag or `HEAD` holds the key; that nothing else does either (`refs/original/`, the reflogs, objects waiting to be pruned), with a message for each; that every commit on `main` and `invoice-rounding` is still there with its author, author date and subject, and that #172 and #174 still have their files, less the key; that the commits before the key keep their hashes and `v0.4.0` its commit; and that `v0.5.0-beta.1` is on `main`'s rewritten #174 and `invoice-rounding` still forks from #172. They know the key by its first group, its length and a hash, so a placeholder in its place is fine. Who did the rewriting doesn't matter.

What they can't check: the hosting service, where the old commits stay readable by their hashes until its support team purges them, and everyone else's copies, which must be cloned again. The walkthrough says what a maintainer does about both.

<!-- stage: stretch2 -->
Catch the next one before review. Three changes:

- **An ignore rule.** People keep keys for their shell in a `.env` file. Make `.gitignore` ignore a file called `.env` in any folder, keeping `/target`. `git check-ignore -v --no-index <path>` says which rule ignores a path, as `<file>:<line>:<pattern>`, a tab and the path; a rule in `.git/info/exclude` works only in your copy, so the test wants one from `.gitignore`.
- **A `Debug` that hides the key.** `ApiKey` derives `Debug`, so `{:?}` of a key, or of anything holding one, prints the key into a log or an error. Write `Debug` for it yourself, so it prints `ApiKey` and none of the key (`ApiKey(<redacted>)`, say). `as_str` still gives the key for the import file.
- **A scan.** Write `tests/no_keys.rs`, a test that fails if a file under a `src/` or `tests/` folder of the workspace, the root package's or a crate's, has anything shaped like a Tallowbook key in it: `TLWB-`, then five groups of four capital letters or digits joined by `-`. There's no regex crate: compare the bytes after each `TLWB-` with the shape. It runs in `cargo test --workspace`, so in CI, before anyone reviews the change. A key-shaped string in your own test would make it fail on itself: build any example key when the test runs.

The project's own `tests/cli.rs` uses a key-shaped pretend key, and no scanner can tell a pretend key from a real one: give it one that isn't key-shaped, such as `test-key`.

The tests in `tests/stretch2.rs` check the ignore rule for `.env`, `crates/hourline-cli/.env` and `samples/.env`, that the Debug output (`{:?}` and `{:#?}`, alone and inside an `Option`) has none of the key's groups, that `as_str` is unchanged, and they do the scan themselves. A `regression` check runs your `tests/no_keys.rs` on the original starter, where it must fail (the pretend key in `tests/cli.rs` is there), and on your code, where it must pass. That shows it finds a key; it can't show it looks in every folder, so that part is yours. If your file also tests its own matcher, that test passes on the original, and the runner shows it in that row as not failing; only one test has to fail there.

A scanner that runs before every commit (a pre-commit hook) or on every push (in CI, or the hosting service's own) catches more than a test can; the walkthrough names some. The app doesn't run hooks or a hosted scanner, so the stage checks the test.

<!-- stage: stretch3 -->
Make the project's rules part of the build, so a reviewer doesn't have to spot them. A `[lints]` table in a `Cargo.toml` sets a crate's lint levels (Cargo 1.74 and later, so within hourline's MSRV). In a workspace, the root's `[workspace.lints]` sets them once, and each package takes them with `workspace = true`:

```toml
# the root Cargo.toml
[workspace.lints.clippy]
todo = "deny"

# each package's Cargo.toml, the root's included
[lints]
workspace = true
```

Every crate, the root package included, should:

- forbid `unsafe_code` (a `rust` lint, so `[workspace.lints.rust]`). `forbid` is `deny` that no `#[allow]` in the code can undo;
- deny `clippy::unwrap_used` and `clippy::dbg_macro` (written without `clippy::` under `[workspace.lints.clippy]`). Both are in clippy's `restriction` group, off unless you ask for them.

Tests may still unwrap and use `dbg!`. A `clippy.toml` at the root sets that, with `allow-unwrap-in-tests = true` and `allow-dbg-in-tests = true`; without it, CI's `cargo clippy --workspace --all-targets` fails on every crate's unit tests.

Then fix what the lints find, without `#[allow]`, as CONTRIBUTING.md asks. The stage's clippy check stops on each one:

```
error: the `dbg!` macro is intended as a debugging tool
error: used `unwrap()` on a `Result` value
```

The tests in `tests/stretch3.rs` read the four `Cargo.toml` files and `clippy.toml` as text, a table and a `name = "level"` line at a time (`name = { level = "deny", priority = 1 }` works too), and check each package's level for the three lints, through the workspace's or its own `[lints]`; and that no `allow`, `expect` or `warn` attribute in any `src/` names one of them. The clippy check then runs on the code.
