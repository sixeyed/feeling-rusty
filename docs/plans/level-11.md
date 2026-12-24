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
- **Checking git state.** Only "Out of date with main" checks the history itself, in its last two stages, with tests that run `git`. For verify to pass them, that challenge's solution ships a history too, and verify replays it in place of the starter's.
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
