# Plan: Level 11, "Maintainer track"

Status: approved 2026-12-24, with every proposal under "Open questions" accepted as written.

## Goal

Level 11 has one challenge (Issue #87: quoted fields) and 28 planned topics, 19 of them uncovered. This plan adds eight challenges and keeps Issue #87 as the first of nine.

Levels 1 to 10 teach the language and its tools. This level teaches the work around the code: picking up someone else's repository, finding where a bug came in, getting a pull request through review, and keeping a project's build, dependencies and releases in order. It is the last level.

Its challenges keep the shape Issue #87 set, which differs from the other levels: kind `issue`, a whole repository in the workspace with its own `README.md`, `CONTRIBUTING.md` and an `ISSUE.md` or `REVIEW.md`, 60 minutes, and a brief that says what is wanted and not where to look.

## The challenges

| Order | Id | Title | Topics | Idea |
|---|---|---|---|---|
| 10 | `l11-issue-quoted-fields` | Issue #87: quoted fields | as built | As built: find a parsing bug nobody has located, pin it, fix its neighbour, finish the pull request. |
| 20 | `l11-first-issue` | Your first issue | choosing an issue, large codebase navigation | A bigger project with five open issues. Work out which one is ready to be picked up, find your way to the code it concerns across three crates, and fix it. |
| 30 | `l11-worked-last-week` | Issue #131: it worked last week | bisecting | A regression somewhere in forty commits. Write the test that tells good from bad, let `git bisect run` find the commit, and fix forward. |
| 40 | `l11-changes-requested` | PR #140: changes requested | review feedback, PR descriptions | Your pull request came back with six review comments. Decide what each one asks for, make the changes, and write the description the reviewer wanted in the first place. |
| 50 | `l11-out-of-date` | PR #152: out of date with main | git contribution workflow, rebasing and conflicts | `main` moved while your branch waited. Rebase, resolve the conflicts so both changes survive, and leave a history the maintainers will merge. |
| 60 | `l11-callers` | Issue #160: don't break the callers | API-compatible changes, semver checks | Add what the issue asks for to a published library without breaking the crates that use it. Then say which of four proposed changes need a major version. |
| 70 | `l11-red-build` | PR #171: the build is red | CI conventions, CI lint gates, feature-matrix testing, MSRV in CI | Four CI jobs fail on your pull request. Read each log, reproduce the failure on your machine, and fix it. |
| 80 | `l11-key-in-history` | Issue #180: a key in the history | secret scanning, static analysis in CI | Someone committed a credential a year ago. Find it, deal with it in the right order, and tighten the project's lints so the next mistake is caught before review. |
| 90 | `l11-new-dependency` | PR #190: one new dependency | dependency audit, supply-chain review, `cargo-deny`, unsafe in dependencies | The capstone: a pull request adds one crate, which brings eleven more. Review what it pulls in and write the policy that would have caught the problems. |

Prerequisites chain in order; Issue #87 keeps `l7-inventory-cli`.

### The repositories

Issue #87 keeps `sepval`. The eight new challenges share one second fictional project, seen at different points in its life: a cargo workspace of three crates and about 2,000 lines, large enough that reading all of it is the wrong way in. Each challenge's starter is its own copy with its own planted problem, so no challenge depends on another's answer. Its name, and every crate name in the level, is checked against crates.io before it is used.

### Stages

**Your first issue**
- core: five issues in `ISSUES.md`. Three `answer` checks: which issue is ready to work on (one is already claimed, one needs a design decision, one can't be reproduced, one is too large), which crate its code lives in, and which function. The brief teaches finding things: `cargo doc`, `cargo tree`, searching for an error message, following a test.
- stretch1: fix the issue. The fix is in one crate; the symptom shows in another.
- stretch2: the fix changed a behaviour a second crate relied on. Find the caller and bring it along.
- stretch3: finish to `CONTRIBUTING.md`: a regression test, a changelog entry, clippy and rustfmt clean.

**Issue #131: it worked last week**
- core: reproduce the report as a test in `tests/repro.rs` that fails today. A `regression` check.
- stretch1: bisect. The tag `v0.4.0` is good and `main` is bad, with forty commits between them. An `answer` check takes the number in the breaking commit's subject line. The brief shows `git bisect run` with the repro test.
- stretch2: fix forward. Reverting the commit fails the tests, because it also fixed something else.
- stretch3: two commits on the way don't build, as happens in real histories. Bisect a second, slower regression past them with `git bisect skip`, and answer which commit.

**PR #140: changes requested**
- core: `REVIEW.md` holds six comments on your diff. Three are plain defects (an unchecked index, a wrong error variant, a missing test case); fix them.
- stretch1: two comments ask for a different design: borrow where you cloned, and return an iterator where you built a `Vec`. The tests take the new signatures.
- stretch2: one comment is wrong. The suggested change breaks a documented case. Three `answer` checks: which comment, which test shows it, and what to do (reply with the evidence, not comply and not ignore).
- stretch3: write `PR.md`, the description: what changed, why, how it was tested, and the issue it closes. Tests check the sections and that it names the behaviour and the issue number. Clippy and rustfmt clean.

**PR #152: out of date with main**
- core: your branch is three commits behind a `main` that touched the same function. Bring `main`'s changes in. The tests need both `main`'s behaviour and yours, so the starter fails them.
- stretch1: the second conflict isn't textual. Everything merges cleanly and the tests fail, because `main` renamed something your code calls. Fix it in the commit where it belongs.
- stretch2: the maintainers want a linear history. Tests run `git` in the workspace: no merge commits, `main` is an ancestor of your branch, the working tree is clean.
- stretch3: tidy the branch: squash the fix-up commits, and give each commit left a subject line in the project's form. Tests read `git log`.

**Issue #160: don't break the callers**
- core: add the option the issue asks for. A second crate in the workspace stands in for the library's users, and it must compile and pass unchanged. The starter's obvious route, a new field on a public struct, breaks it.
- stretch1: make the next addition free: `#[non_exhaustive]`, a builder or a `Default`, and private fields.
- stretch2: retire a badly named function without removing it: `#[deprecated]` with a note, the old name forwarding to the new, and the callers still building without warnings being errors.
- stretch3: four proposed changes, each an `answer` check, major or minor: a new required trait method, a new enum variant on an exhaustive enum, a widened parameter type, a new default feature. The walkthrough runs `cargo semver-checks` on each.

**PR #171: the build is red**
- core: the lint job. `ci.yml` in the repository shows what CI runs. Reproduce the clippy and rustfmt failures locally and fix them without `#[allow]`.
- stretch1: the feature-matrix job. The crate builds with default features and not with none. Find the code that assumes a feature and gate it.
- stretch2: the MSRV job. `Cargo.toml` promises a `rust-version` and the code uses a newer standard-library function. Replace it. Checked with clippy's `incompatible_msrv` lint.
- stretch3: the test job fails only in CI: a test depends on the order of a `HashMap` and on the current directory. Make it deterministic. Then add the job the workflow is missing.

**Issue #180: a key in the history**
- core: find it. `answer` checks: the file, the number of the commit that added it, and whether deleting the file in a new commit removes it (no).
- stretch1: deal with it in order: `answer` checks on what comes first (revoke the key, then clean up), and the code changes to read the key from the environment, with a clear error when it's missing.
- stretch2: stop the next one: an ignore rule, a `Debug` implementation that redacts the key, and a test that fails if anything shaped like the project's keys appears under `src/` or `tests/`.
- stretch3: lints as policy: a `[lints]` table in `Cargo.toml` that forbids `unsafe_code`, denies `clippy::unwrap_used` and `clippy::dbg_macro` outside tests, and the fixes that makes necessary.

**PR #190: one new dependency** (capstone)
- core: what did it pull in? `cargo tree`, `cargo tree -d` and `cargo tree -i`. `answer` checks: how many crates the pull request adds, which crate is now present in two versions, and what brings in the second.
- stretch1: read what you're about to run. One of the new crates has a build script that does more than build, one is a misspelling of a well-known name, and one uses `unsafe` where the rest don't. `answer` checks name each.
- stretch2: write `deny.toml`: licences allowed, the two crates banned, sources limited to the registry. Checked by running `cargo deny`.
- stretch3: do without it. Replace the new dependency with thirty lines of your own, so the tree is back to what it was and the tests still pass.

## Engine and image

- **Histories.** Three challenges need a repository with a past (bisect, out of date, key in history). A challenge can ship a `history/` folder of patch files in `git format-patch` form, with branches and tags named in `challenge.toml`. When a workspace is created or reset, the engine replays them as real commits with fixed authors and dates, so every learner gets the same hashes, and puts the learner's work on top. Verify checks that the replayed history ends in exactly the starter's files.
- **Checking git state.** Only "Out of date with main" checks the history itself, in its last two stages, with tests that run `git`. For verify to pass them, that challenge's solution ships a history too, and verify replays it in place of the starter's. (As built, "A key in the history" checks a rewritten history too, and its solution ships one: see "As built".)
- **`cargo deny`.** A new `deny` check kind runs `cargo deny check` in the workspace. Where `cargo-deny` isn't installed it is skipped, with the same rules as `miri`: the stage needs another check that fails on the starter. The image adds the `cargo-deny` binary.
- **`--no-default-features`** on a `test` check, if it isn't already possible; to confirm in the first task.
- **git becomes necessary** for three challenges. The image has it. A learner without it sees those challenges say so when the workspace is created.

## Open questions

- **Split the level?** Nine challenges of 60 minutes is about nine hours; finished levels are six to eight challenges and about six hours. The natural split is contributing (the first six) and keeping a project healthy (the last three), which leaves a three-challenge Level 12. Proposed: no split. One longer final level, in that order, with the three project-health challenges as its closing run.
- **Real git history.** Three ways:
  1. *Real, and checked.* As above: histories replayed into the workspace, and one challenge whose tests read `git log`. Costs: an engine change, a second kind of solution for verify, and git as a requirement for three challenges.
  2. *Real, not checked.* Histories replayed, but every check is an `answer` or an ordinary test on the files. A learner could merge where the brief says rebase and still pass.
  3. *No history.* Bisecting over numbered snapshot folders, conflicts as files with markers already in them. No engine change, and not much like the real thing.

  Proposed: option 1. Rebasing someone else's moving branch is the skill people arrive at their first open-source pull request without. Option 2 is the fallback if verifying a solution history turns out to be awkward.
- **Which tools run for real.** `cargo-deny` is one binary and works offline for licences, bans and sources, so it runs. Proposed for the rest:
  - *Advisories* (`cargo deny check advisories`, `cargo audit`) need the advisory database and a crate with a real vulnerability in the image. The brief shows a report and the walkthrough covers running it.
  - *`cargo-semver-checks`* needs a published baseline to compare with. The crate that stands in for the callers pins the same thing, and the walkthrough runs the tool.
  - *MSRV* would need a second, older toolchain in the image. Clippy's `incompatible_msrv` lint checks the same promise on stable.
  - *The feature matrix* is two `test` checks, not `cargo-hack`.
  - *CI itself* can't run here. The repository has a real workflow file to read and a log for each failed job, and each job maps to a check the runner does have.
  - *Secret scanners* (gitleaks and the like) are named in the walkthrough. The stage's own test does a scanner's job for one key format.
- **Nothing in the level is dangerous to build.** The suspicious build script in the capstone only prints what a hostile one would have done. The leaked key is in an invented format that no provider issues, so GitHub's push protection and anyone's scanner stay quiet about this repository. Every dependency in the capstone is a fictional crate shipped with the challenge, not a real one with a real flaw.
- **One shared project.** Proposed as above: eight challenges in one fictional repository. The alternative is a small purpose-built repository for each, which is easier to write and loses the experience of a codebase too big to read.
- **Sixty minutes.** Proposed: all nine at 60, as Issue #87 is.

## Not in this plan

- Hosting: forks, remotes, `gh`, opening a real pull request. Everything happens in the local repository.
- Release work: tagging, publishing, changelog tooling. Level 8 covers publishing.
- Writing CI from scratch, and anything specific to one CI provider beyond reading a workflow file.
- `cargo vet`, `cargo-geiger` and SBOMs, beyond the reading links.
- A Level 12.

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all nine challenges and no uncovered topic at any level.
- Level 11 opens in the app without `--all-levels`, and the README no longer says a level is unfinished.
- The image builds, and every Level 11 solution passes in it with no network, the `deny` and git checks included.

## Checks as built

Every stage's checks, as committed in its `challenge.toml`. A stage with no `checks` array runs its own `tests/<stage id>.rs` and nothing else; that is written "test" below. A `test` check with a `target` runs that file in place of the stage's own, and the file arrives in the workspace with its stage.

| Challenge | Stage | Checks |
|---|---|---|
| Issue #87: quoted fields | core | test |
| Issue #87: quoted fields | stretch1 | test; regression (`regression`, a file the learner writes) |
| Issue #87: quoted fields | stretch2 | test |
| Issue #87: quoted fields | stretch3 | test; clippy |
| Your first issue | core | answer `ISSUE.txt` = `121`; answer `CRATE.txt` = `hourline-core`; answer `FUNCTION.txt` = `week_start` |
| Your first issue | stretch1, stretch2 | test |
| Your first issue | stretch3 | test; regression (`regression`, a file the learner writes); clippy; fmt |
| Issue #131: it worked last week | core | test |
| Issue #131: it worked last week | stretch1 | answer `COMMIT.txt` = `86` |
| Issue #131: it worked last week | stretch2 | test; regression (`repro`, a file the learner writes) |
| Issue #131: it worked last week | stretch3 | answer `SLOW_COMMIT.txt` = `146` |
| PR #140: changes requested | core | test; regression (`gaps`, the pull request's own file, which the learner adds a case to) |
| PR #140: changes requested | stretch1 | test |
| PR #140: changes requested | stretch2 | test; answer `COMMENT.txt` = `7`; answer `TEST.txt` = `an_entry_inside_a_longer_one_leaves_no_gap`; answer `ACTION.txt` = `reply` |
| PR #140: changes requested | stretch3 | test; clippy; fmt |
| PR #152: out of date with main | core | test |
| PR #152: out of date with main | stretch1 | test; clippy |
| PR #152: out of date with main | stretch2, stretch3 | test |
| Issue #160: don't break the callers | core, stretch1 | test |
| Issue #160: don't break the callers | stretch2 | test; clippy |
| Issue #160: don't break the callers | stretch3 | test; answer `TRAIT.txt` = `major`; answer `VARIANT.txt` = `major`; answer `PARAMETER.txt` = `minor`; answer `FEATURE.txt` = `minor`; clippy; fmt |
| PR #171: the build is red | core | test; fmt; clippy |
| PR #171: the build is red | stretch1 | test; test (no default features) |
| PR #171: the build is red | stretch2 | test; clippy |
| PR #171: the build is red | stretch3 | test |
| Issue #180: a key in the history | core | answer `FILE.txt` = `crates/hourline-cli/src/config.rs`; answer `COMMIT.txt` = `172`; answer `REMOVED.txt` = `no` |
| Issue #180: a key in the history | stretch1 | answer `FIRST.txt` = `revoke`; test; source; source; test (`stretch1_history`) |
| Issue #180: a key in the history | stretch2 | test; regression (`no_keys`, a file the learner writes) |
| Issue #180: a key in the history | stretch3 | test; clippy |
| PR #190: one new dependency | core | test; answer `ADDED.txt` = `12`; answer `TWICE.txt` = `glyphspan`; answer `SECOND.txt` = `wrapline` |
| PR #190: one new dependency | stretch1 | test; answer `BUILD.txt` = `hueprobe`; answer `MISSPELT.txt` = `glyhpspan`; answer `UNSAFE.txt` = `numalign` |
| PR #190: one new dependency | stretch2 | test |
| PR #190: one new dependency | stretch3 | test; deny; clippy; fmt |

Every `clippy` check is `cargo clippy --all-targets -- -D warnings` with the default features, and every `fmt` check is `cargo fmt --check`. The `deny` check is `cargo deny --offline --config deny.toml check licenses bans sources`, against the `deny.toml` the learner wrote in stretch 2.

The `source` checks. Strings count, comments don't.

| Challenge | Stage | File | Needs | Forbids | Message |
|---|---|---|---|---|---|
| Issue #180: a key in the history | stretch1 | `crates/hourline-cli/src/invoice.rs` | | `option_env!`, `env!` | Read the key when hourline runs, not when it's built |
| Issue #180: a key in the history | stretch1 | `crates/hourline-cli/src/main.rs` | `env::var` | | Give the command the real environment in main.rs |

Many of the level's lessons are pinned by stage tests that run a tool and read what it says, rather than by a check kind of their own: `git` in Issue #131's core (each end of the range exported with `git archive` and the learner's `tests/repro.rs` run against it), in every stage of PR #152 and in Issue #180's `stretch1_history`; a nested `cargo` in PR #171's stretch 3 and in Issue #131's core; `cargo tree` in PR #190's stretch 3; and `cargo deny` on fixtures in PR #190's stretch 2.

## As built

Where the level differs from the design above, and why.

- **Histories.** A challenge's `challenge.toml` names its histories in `[[history]]` tables: a branch, the folder of its patches, the branch and patch it starts from (`from`), any tags as a name and a patch number, and which branch is checked out. When a workspace is made or reset, the engine replays the patches with `git am`, giving every commit's author, committer and both dates from its patch, so the hashes are the same on every machine, and it runs git with the user's and the system's configuration ignored. With a history there is no "Starter code" commit: the checked-out tip is the starter. The challenge's own test files, `/target/` and `/Cargo.lock` are left untracked and listed in `.git/info/exclude`, so they never show in `git status` and no checkout touches them. Verify checks that every patch applies, that no patch's `From:` line is folded, that the checked-out tip holds exactly the starter's files, and that no commit touches a stage's test file, a test file the learner writes, or a path with a component named `target`, `Cargo.lock`, `.git` or `.DS_Store`, at any depth and in any letter case. When a patch doesn't apply, the error names it, wherever it stopped in a run of patches by one author. Without git on the `PATH`, creating such a workspace says the challenge needs git. `.gitattributes` keeps the three history challenges' `starter/` files byte for byte on checkout (`-text`), as it already did for `*.patch`, so a Windows checkout with `core.autocrlf` can't turn the starter's line endings into CRLF against an LF history and fail verify's tip check.
- **Solution histories.** A `[[solution_history]]` is replayed in place of the starter's history when verify checks the solution, and its tip must be the starter with the solution laid over it. Two challenges have one, not one as designed: PR #152 (`decimal-total` rebased onto `main` as two commits) and Issue #180 (every branch and tag rewritten without the key, then the learner's four commits).
- **Git that checks git.** Every process a check starts, and verify's lint of a solution, runs without any `GIT_*` variable, so a `GIT_DIR` inherited from a git hook can't point a challenge's tests at another repository. The stage tests that run `git` do it in `CARGO_MANIFEST_DIR` with `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`.
- **Missing test files put back.** In a workspace with a history the stage test files are ignored, so `git clean -fdx` deletes them, and before this change every stage was then a build error until a reset, which throws the learner's rebase away. Now every check, from the page or the file watcher, first copies back any test file of an unlocked stage that is missing. It never overwrites one that is there and never adds a locked stage's. PR #152's brief says so, and still tells the learner to leave out `-x`.
- **The content folder is made absolute.** `git am` runs inside the replay's repository, so with a relative `--content` (as `scripts/check.sh` and CI run verify) it couldn't find the patches. Loading content now makes its folder absolute, and the replay does the same for the workspace.
- **The `deny` check.** `{ kind = "deny" }` runs `cargo deny --offline --config deny.toml check` with `licenses`, `bans` and `sources`, or the ones its `checks` key names, and shows cargo-deny's report. `advisories` is refused when the challenge loads, since it needs the advisory database. A workspace with no `deny.toml` fails, saying so, and the check pins no policy of its own: the learner writes the file. Where cargo-deny isn't installed the check is `skipped`, with `cargo install --locked cargo-deny@0.22.3`. The rules verify had for `miri` now cover any check that can be skipped: a stage needs another kind of check, and the starter must fail each such stage with those checks left out. Verify also requires every `deny` check to fail on the starter.
- **The pinned cargo-deny.** One file at the root of the repo, `cargo-deny-release`, pins the release, 0.22.3, and the SHA-256 of its prebuilt Linux tarballs for both architectures. The engine reads the version when it is built, for the install command it shows. `scripts/install-cargo-deny.sh`, which the Dockerfile and CI run, downloads the tarball and refuses one whose checksum doesn't match. `scripts/check.sh` stops if cargo-deny isn't installed, and notes a version other than the pinned one.
- **`no_default_features`.** The first task found that a `test` check couldn't turn the default features off, so `test` and `miri` checks take `no_default_features = true`, and the row in the runner says so. PR #171's feature-matrix stage uses it.
- **Unknown keys on a check.** Loading ignores a key a check's kind doesn't take, so a misspelt one did nothing. Verify now refuses any such key, and says which kinds take it, if any do.
- **A git identity in the image.** git refuses to commit without a name and an email, and the image had neither, so the learner's own commits, rebases and merges failed there. The image sets `user.name` "Rusty learner" and `user.email` "learner@localhost" system-wide, so a learner's own `git config --global` wins. The engine's git ignores it, so a replayed history is the same in the image as anywhere.
- **The shared project.** It is `hourline`, a timesheet tool: a workspace of `hourline-core`, `hourline-report` and `hourline-cli` under a root package, version 0.4.0, MSRV 1.74. `docs/plans/level-11-project.md` describes it and records, for each challenge, what was planted where and which numbers, people and items are used only there.
- **Issue #87's place.** Its `challenge.toml` had no `order`, so it took the default, 100, and listed after the capstone, though it is the level's first challenge and Your first issue names it as its prerequisite. It now has `order = 10`, as the table above gives it.
- **Your first issue:** as designed.
- **Issue #131: it worked last week:**
  - Core is pinned by a stage test, not the `regression` check the design named. A `regression` check needs the learner's test to pass on their code, and the fix doesn't come until stretch 2. So `tests/core.rs` exports `v0.4.0` and the tip `main` started at with `git archive`, puts the learner's `tests/repro.rs` beside each, and runs it with cargo there: it must pass at the tag and fail at the tip. The tip is named by its hash, so committing to `main` moves neither end. The `regression` check moved to stretch 2, fix forward, where both its halves fit.
  - The history has forty-nine commits after the release, not forty, so that each regression has decoys among the commits the reporter's dates leave as suspects.
  - The slower regression is left in the solution, as the design only asks which commit; the walkthrough says how to fix it.
- **PR #140: changes requested:**
  - The review has eight comments, not six. With six, the wrong one was the only comment left once core and stretch 1 had named the others, so the first answer was free. Two sound comments (2 and 3) are left for stretch 2 as well, so "which is wrong" is a choice among three, and comment 7 is the wrong one.
  - The check that comments 2 and 3 were applied is in stretch 3's tests. In stretch 2 a failing test naming them would give away which comment is wrong, since a learner sees the stage's tests fail before answering.
- **PR #152: out of date with main:**
  - The conflict git can't see is a deprecation, not a rename: `main` renamed `Duration::decimal` to `decimal_hours` and kept the old name as a `#[deprecated]` forwarder, so the branch still builds and only the `-D warnings` clippy check fails. A hard rename would have failed core's build too and merged the two stages. Stretch 1's test builds every commit on the branch, exported with `git archive`, so the fix has to be in the commit that needs it.
  - Every stage's tests run git, not only the last two: core's to see that no rebase or merge is left half done, stretch 1's to build each commit, and stretches 2 and 3's to read the history.
- **Issue #160: don't break the callers:** the library's users are two crates, `callers/billsmith` and `callers/weekboard`, outside the workspace and dev-dependencies of the root package, not one crate in the workspace. They break in different ways (`..` survives a new field, a full struct literal doesn't), and outside the workspace they are other people's code, out of reach of the project's lint gates.
- **PR #171: the build is red:** the `msrv` job in the project's workflow has a clippy step, `cargo clippy --workspace --all-targets -- -A clippy::all -D clippy::incompatible_msrv` with `CLIPPY_CONF_DIR` pointing at a `clippy.toml` that says 1.74, before the two steps that install Rust 1.74 and check with it. No old toolchain can run here, so the stage is checked with that lint on stable, and the job's log is real output from it. The pull request had raised `rust-version` to 1.77 to quiet the lint, which hides `slice::chunk_by` from ordinary clippy; the fix puts 1.74 back. The job the workflow is missing is `docs`, `cargo doc` with `-D warnings`, which finds a broken link the pull request added.
- **Issue #180: a key in the history:** stretch 1 checks a real rewrite of the history: `stretch1_history` requires the key to be gone from every branch and tag and from everything else git keeps (filter-branch's backups, the reflogs, objects nothing points at), with every commit still there with its author, date and message, and nothing before the key rewritten. So the design's sentence that only "Out of date with main" checks the history is no longer true. The key is in an invented format, `TLWB-` and five groups of four, for an invented service, and appears in full only in the history's patches.
- **PR #190: one new dependency:**
  - One of the twelve crates, `fillchar`, comes from an invented registry, `wharf`, replaced in `.cargo/config.toml` by a directory under `vendor/`. The other eleven are path dependencies. The sources lesson needs a crate from somewhere other than the registry, and a git dependency can't be resolved offline from a vendored copy without a `Cargo.lock`, which challenges don't ship. Nothing touches the network.
  - The engine's `deny` check is in stretch 3, not stretch 2. A correct policy makes cargo-deny fail on the pull request's workspace, so a `deny` check couldn't pass in stretch 2. There the policy is pinned by tests that read `deny.toml` and run cargo-deny with it twice: on a package that depends on the pull request's crates, which it must turn down for the licence, the two banned crates and the unknown registry, and on generated crates under each licence `CONTRIBUTING.md` allows, which it must accept. Stretch 3's `deny` check runs on the tree with the dependency gone.
  - Without cargo-deny, stretch 2 is pinned only by the text tests, which can be fooled, and the brief says so.
  - The suspicious build script, in `hueprobe`, watches `TERM`, `COLORTERM`, `HOME`, `SSH_AUTH_SOCK` and `CARGO_HOME` with `rerun-if-env-changed`: variables a colour probe has no use for, but none that can hold a token, key or password. Cargo writes the value of every watched variable into the build script's fingerprint under `target/`, so a script that watched a registry token would have copied the learner's real one onto their disk. The first version did; the walkthrough now quotes the fingerprint line and teaches that the list of watched variables is part of the review. The other build script, `glyphspan`'s, watches none.
  - Stretch 2's tests accept a stricter policy than rule 5 asks for (wildcards or several versions denied, private crates ignored, build executables denied) and still refuse each weakened one tried.
- **What no check sees, level-wide.**
  - The member crates' own unit and doc tests. Stage tests live in the root package, and the `unit` and `doctest` checks see only that package, so a broken doc example in `hourline-core` reaches mastered. PR #140's brief says so: the project's own tests are the learner's to run, as CI and the reviewer would.
  - Revoking the key. Issue #180 asks what comes first and checks the answer; nothing can check that a key was revoked.
  - Hosted CI. The workflow files are real and read by the tests, and each job maps to a check the runner has, but no workflow runs.
- **The image.** Its pre-fetch ran `cargo fetch --manifest-path` from the home folder, and cargo reads `.cargo/config.toml` from the folder it runs in, not the manifest's, so PR #190's starter stopped the build with "registry index was not found in any configuration: `wharf`". The fetch now runs in each starter's folder, as a check does. The image also has cargo-deny 0.22.3 and the git identity above, and `image.yml`'s pull request path filter now names `cargo-deny-release` and `scripts/install-cargo-deny.sh`, which the Dockerfile copies in. Its size (`docker image inspect`'s `Size`) was 2,941,420,033 bytes before the level's engine work, 2,954,538,760 bytes with cargo-deny added, and 2,963,097,665 bytes as built for this level's opening, 21.7 MB more than before; the aarch64 cargo-deny binary is 7.8 MB of that.
- **The container.** With `--network none` and `CARGO_NET_OFFLINE=true`, as the image's own user, `rusty verify` passed every challenge with no `miri` or `deny` check skipped: 80 challenges in 333 seconds on an Apple silicon Mac. In a container from the image, starting the three history challenges replayed them to the tips `docs/plans/level-11-project.md` records: `ba0d95a` for Issue #131's `main`, `686aca8` and `443c83f` for PR #152's `main` and `decimal-total`, and `27ed711` and `e4f84f3` for Issue #180's `main` and `invoice-rounding`. In PR #152's workspace, `git clean -fdx` deleted `tests/core.rs`; the next check put it back, unchanged, and ran it.
