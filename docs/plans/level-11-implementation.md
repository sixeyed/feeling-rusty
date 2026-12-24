# Level 11 "Maintainer track" Implementation Plan

**Goal:** Build the eight new Level 11 challenges, git histories in workspaces, a `deny` check kind with `cargo-deny` in the image, and open the level.

**Architecture:** Challenges under `content/l11-maintainer/`, each a whole repository of kind `issue` in the shape of `issue-quoted-fields`. The eight new ones are copies of one fictional cargo workspace at different points in its life. The engine gains two things: a challenge can ship patch files that are replayed into real commits when its workspace is created, and a check kind that runs `cargo deny check` and is skipped when the tool is missing.

**Tech Stack:** Rust 1.100 stable; git; `cargo-deny` (Task 1 picks the version to pin).

**Spec:** `docs/plans/level-11.md`

## Global Constraints

- No dependency on crates.io in any challenge. The capstone's dependencies are fictional crates shipped inside the challenge as path dependencies. Every crate and project name in the level is checked against crates.io (no such crate) before it is used.
- Tools: every stage's required checks work with cargo, rustc, clippy, rustfmt and git. The `deny` check is the one exception and never decides a pass on its own.
- Nothing is dangerous to build or to push: the suspicious build script only prints; the leaked key is in an invented format that matches no provider's (check it against GitHub's supported secret-scanning patterns); no real vulnerable crate, no network call, nothing reads outside the workspace.
- Kind `issue`, `estimate_minutes = 60`, `edition = "2021"`. One core plus three stretches; core 15–20 minutes.
- Each repository has `README.md` (what it does, how the source is laid out), `CONTRIBUTING.md` (what a pull request needs) and the `ISSUE.md`, `ISSUES.md` or `REVIEW.md` the challenge turns on, written as its maintainers and reporters would write them. The brief says what is wanted and never where the problem is.
- Each challenge's starter is self-contained: no challenge needs another's answer, and the shared project's planted problem in one challenge is absent or already fixed in the others.
- Tests are deterministic: no network, nothing timed, no real randomness, no dependence on `HashMap` order (except the planted test in Red build), no environment variable or working directory changed by a test. A test that runs `git` runs it in `CARGO_MANIFEST_DIR`, with the user's git configuration ignored (`GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`), and asserts only what holds on git 2.39 and later, on macOS and Linux.
- An `answer` check's expected value is short and has one spelling: a number, an issue or commit number from a subject line, a crate or function name, or one word from a list the brief gives. Never a commit hash.
- 3–7 tests per stage, descriptive names. Exactly three hints per stage, graded, to the standard in `docs/authoring.md`. Hint 3 doesn't list every step or state the conclusion.
- Walkthrough 150–350 words per stage plus commands or code. Its claims about git, cargo, clippy, `cargo-deny`, `cargo-semver-checks`, semver and GitHub Actions are exact and checked against the current documentation (the Cargo Book's semver chapter, git's manual pages, the cargo-deny book, docs.rs), not from memory.
- The brief names every command the learner is expected to use for the first time, with one example on something that isn't the exercise, and every error or tool output they are bound to meet, as the installed tool prints it.
- A stage's lesson can't be skipped: each is pinned by a test, a lint, an `answer`, a `regression`, a `source` or a `deny` check. The report names the pin for each stage, and anything the checks can't see.
- Everything is original; no scenario reuses an existing challenge's. No emojis. Plain, friendly, direct prose, British spelling.
- `starter/` is rustfmt-clean except deliberately broken code; the solution is clippy- and rustfmt-clean.
- `order`, titles, ids and prerequisites as the spec says.
- Leave no `Cargo.lock`, `target/` or `.git` under `content/`.
- Work on the branch `features/level-11`. Commit by path only (`git commit -m ... -- <paths>`); never push.

## Review Focus

- **A check that passes with the lesson skipped.** A merge where the stage says rebase; a revert where it says fix forward; an answer found by reading the solution's diff in the history; a `deny.toml` that allows everything; a lint silenced with `#[allow]`; the callers crate edited to fit the library. Each is pinned, and the pin is reported.
- **A history that isn't the same everywhere.** Commit hashes, patch application and `git log` output across git versions, platforms, line endings, a learner's own `user.name`, `init.defaultBranch`, `commit.gpgsign`, `core.autocrlf` and global hooks. Replay the same history on macOS and in the image and compare every hash.
- **The learner's files and the history.** Stage test files arriving later, a reset, a workspace made by an older version of the app, uncommitted work when a test asks for a clean tree, the "Starter code" commit: none may break a git-reading test or lose the learner's work.
- **An answer with more than one honest spelling.** `#131` against `131`, a path against a file name, a crate against its package name. The brief gives the form, and the check accepts what a careful learner would type.
- **Build time.** A three-crate workspace is built for every check. A first run of each stage must finish inside the runner's limits on macOS and in the image.

---

### Task 1: Probes, topics and the guide

**Files:** Modify `content/coverage/topics.toml`, `docs/authoring.md`. No engine change in this task.

- [ ] Probe with throwaway challenges in a temporary content directory outside the repo, through `cargo run -- --content <tmp> verify` and the runner's API on a temporary server, on macOS and in the image. Record each result:
  (a) a starter that is a cargo workspace of three member crates, about 2,000 lines, with stage tests in one member or at the root: where the engine expects `tests/<stage>.rs`, and how long each check kind takes cold and warm;
  (b) a `test` check that needs `--no-default-features`: possible today or not;
  (c) a `clippy` check with a `rust-version` in `Cargo.toml` and a newer std function: `clippy::incompatible_msrv` fires under `-D warnings`; and with a `[lints]` table denying `unsafe_code`, `clippy::unwrap_used` and `clippy::dbg_macro`: how tests are exempted;
  (d) a test that runs `git log` in the workspace through the runner: works on macOS and in the image as the image's user;
  (e) dot-folders in a starter (`.github/workflows/ci.yml`, `.gitignore`): copied into the workspace and shown by the page, or not;
  (f) a history of 40 patches made with `git format-patch` and replayed with `git am` under fixed author and committer names and dates: the same hashes on macOS and in the image, and how long the replay takes;
  (g) `cargo deny --offline check licenses bans sources` on a workspace with path dependencies: works with no network and no advisory database; the newest `cargo-deny` release with a prebuilt binary for Linux amd64 and arm64, its size, and its checksum source. Do not change the Dockerfile.
- [ ] Choose the shared project's name and its three crates' names, and confirm crates.io has none of them.
- [ ] Give each of the 19 uncovered Level 11 topics a `title` and two or three `links`, in the style of the other levels. Check every link: HTTP 200, and any `#anchor` exists in the page.
- [ ] `docs/authoring.md`: a section, "An issue challenge", with what an author needs from this plan's Global Constraints; 10 to 15 lines.
- [ ] `cargo run -- --content content verify` still prints `ok` for every challenge.
- [ ] Commit: "Give the Level 11 topics titles and reading links"

### Task 2: Histories

**Files:** `crates/feeling-rusty/src/` (content, workspace, verify), `docs/authoring.md`, `docs/api.md` if the API changes, tests.

**Interfaces — Produces:** a challenge folder may hold `history/`, declared in `challenge.toml`:

```toml
[[history]]
branch = "main"
patches = "history/main"            # NNNN-*.patch files, git format-patch form, replayed in order
tags = { "v0.4.0" = 12 }            # tag name = number of the patch it points at

[[history]]
branch = "trim-padding"
from = { branch = "main", patch = 37 }   # forks from main after its patch 37
patches = "history/trim-padding"
checkout = true                     # the branch the learner starts on; exactly one
```

A solution may hold `solution/history/` in the same form with `[[solution_history]]` entries; verify then builds the solution's repository from it.

- [ ] When a workspace is created, and when it is reset, the engine replays the history into real commits before the learner's files go in: fixed author and committer names, emails and dates taken from each patch, the user's and the system's git configuration ignored, no hooks, no signing. The same history gives the same hashes on every machine.
- [ ] The tree at the tip of the `checkout` branch equals the starter's files, leaving out the stage test files that arrive later. Verify fails a challenge where it doesn't, where a patch doesn't apply, or where `[[history]]` is malformed (no `checkout`, two of them, a `from` that doesn't exist).
- [ ] The stage test files and the "Starter code" commit: decide how they sit on top of the history so that a test asking for a clean working tree, a linear history or the commits since `main` can be written and can pass, before and after later stages unlock. Document the rule in `docs/authoring.md`.
- [ ] A challenge with a history needs git. Where git is missing, creating its workspace fails with a message that says so; challenges without a history behave as before.
- [ ] Verify builds starter and solution repositories the same way the runner does, so tests that run `git` see what a learner's would. A workspace made before this change keeps working.
- [ ] Tests first, for: replay gives the expected hashes (compare with constants); tags and the fork point; tip differs from the starter is rejected; reset rebuilds the history; no history, no change; the user's git configuration (a `user.name`, `commit.gpgsign = true`, a global hook) changes nothing.
- [ ] `scripts/check.sh` passes. Commit: "Give a challenge's workspace a git history replayed from patches"

### Task 3: The `deny` check

**Files:** `crates/feeling-rusty/src/` (checks, verify, the API types), `Dockerfile`, `.github/workflows/ci.yml`, `scripts/check.sh`, `docs/api.md`, `docs/authoring.md`, tests.

**Interfaces — Produces:** a stage check `{ kind = "deny" }` with an optional `checks = ["licenses", "bans", "sources"]` (that list is the default).

- [ ] The check runs `cargo deny --offline check <checks>` in the workspace with the same process handling and output limits as `clippy`, and shows cargo-deny's own report on failure. A missing `deny.toml` fails with a message that says so.
- [ ] Where `cargo-deny` isn't installed the result is `skipped`, with the install command. It follows `miri`'s rules: a stage needs a check that is neither `miri` nor `deny`, and verify requires the starter to fail each stage that has one with those checks left out. Reuse that code, don't copy it.
- [ ] Verify runs `deny` checks when the tool is present (starter fails, solution passes) and counts the ones it skipped, as for `miri`.
- [ ] The image installs a pinned `cargo-deny` release, checksum verified, as Task 1 found. CI and `scripts/check.sh` install or find it so the checks run there.
- [ ] Tests first, for: passes; fails with the report; skipped when missing (binary name overridden in the test); a stage with only a `deny` check is rejected.
- [ ] `scripts/check.sh` passes. Commit: "Add a deny check that runs when cargo-deny is installed"

### Task 4: The project, and Your first issue

**Files:** `content/l11-maintainer/first-issue/`.

- [ ] Build the shared project as this challenge's solution: a cargo workspace of three crates, about 2,000 lines, with its own tests, `README.md`, `CONTRIBUTING.md`, `CHANGELOG.md` and `.github/workflows/ci.yml`. It does one believable job, with a core library, a second library built on it and a command-line front end, so that a symptom in one crate can have its cause in another. Clippy- and rustfmt-clean. No `unsafe`, no dependencies.
- [ ] Write `docs/plans/level-11-project.md`: what the project does, its layout, its public API, and a table of which challenge plants what and where, so later tasks don't collide. Later tasks add their row.
- [ ] Then the challenge, as the spec's stages say: `l11-first-issue`, order 20, topics `choosing-an-issue`, `large-codebase-navigation`, prerequisite `l11-issue-quoted-fields`.
- [ ] `cargo run -- --content content verify --only l11-first-issue` prints `ok`. Commit: "Add Your first issue, a Level 11 challenge on choosing an issue and finding your way round"

### Tasks 5 to 11: the challenges

One task per challenge. The spec's table and stage lists say what to build. Each starts from the project as Task 4 left it (its solution), at whatever earlier or later point in the project's life the challenge needs.

| Task | Directory | Id | Order | `topics` | Needs |
|---|---|---|---|---|---|
| 5 | `worked-last-week/` | `l11-worked-last-week` | 30 | `bisecting` | history: `main`, tag `v0.4.0`, forty commits, two that don't build |
| 6 | `changes-requested/` | `l11-changes-requested` | 40 | `review-feedback`, `pr-descriptions` | |
| 7 | `out-of-date/` | `l11-out-of-date` | 50 | `git-contribution-workflow`, `rebasing-and-conflicts` | history: `main` and the learner's branch; a solution history |
| 8 | `callers/` | `l11-callers` | 60 | `api-compatible-changes`, `semver-checks` | |
| 9 | `red-build/` | `l11-red-build` | 70 | `ci-conventions`, `ci-lint-gates`, `feature-matrix-testing`, `msrv-ci` | a log file for each failed job |
| 10 | `key-in-history/` | `l11-key-in-history` | 80 | `secret-scanning`, `static-analysis-in-ci` | history: `main`, the key added and later "removed" |
| 11 | `new-dependency/` | `l11-new-dependency` | 90 | `dependency-audit`, `supply-chain-review`, `cargo-deny`, `unsafe-in-dependencies` | twelve fictional crates as path dependencies; a `deny` check |

Each task:

- [ ] Read `docs/authoring.md`, `docs/plans/level-11-project.md`, the spec's stages for this challenge, and `issue-quoted-fields` as the model for layout and tone.
- [ ] Write solution and tests first; confirm each stage's tests pass on the solution and fail on the starter for the reason the stage teaches.
- [ ] A history is made in a scratch repository outside the repo and exported with `git format-patch`; the commits read like a real project's, with different authors and plausible dates, and no commit message gives an answer away.
- [ ] Brief, hints and walkthrough to the constraints. Try to pass each stage with the lesson skipped and record what stopped you.
- [ ] `cargo run -- --content content verify --only <id>` prints `ok`; the solution's tests pass 30 runs on macOS and in the image.
- [ ] Add the challenge's row to `docs/plans/level-11-project.md`.
- [ ] Commit: "Add <Title>, a Level 11 challenge on <topics>"

### Task 12: Open the level

- [ ] `content/levels.toml`: Level 11 `ready = true`. README, `docs/design.md` and the page's counts updated, and nothing left saying a level is unfinished; `web/dist` rebuilt if the page changed.
- [ ] `docs/plans/level-11.md`: "Checks as built" and "As built".
- [ ] `scripts/check.sh` passes; no topic uncovered at any level; the image builds and every Level 11 solution passes in it with no network, the `deny` and git-reading checks included.
- [ ] Commit: "Open Level 11"
