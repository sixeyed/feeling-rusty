# Design

What Feeling Rusty? is for, the decisions behind it, and what was ruled out. For the mechanics see [api.md](api.md) (the HTTP API) and [authoring.md](authoring.md) (the challenge format).

## Intent

A practice app that takes a learner from Rust beginner to someone who can pick up a meaningful issue on a real Rust project and fix it. The learner comes for one challenge at a time, each under an hour.

## Goals

- A challenge is 30 to 50 minutes, or an hour in the last level: one core exercise plus three stretches that build on it.
- The learner works on the real toolchain: cargo, rustc errors, clippy and rustfmt, on real files on their own disk.
- A tutor inside the app explains errors, says why a solution fails and gives graded hints.
- A clear path through eleven levels, with progress saved between sessions.
- The last level is practice at maintainer work: reading unfamiliar code, reproducing a bug report, fixing it, and finishing the way a maintainer would.

## Anti-goals

- A tutor that hands over the solution when asked for "help". It coaches.
- Toy exercises that never touch real tooling. If a learner finishes and still can't read a compiler error or a stranger's crate, the product failed.
- Challenges that can't be checked by machine.
- Streaks, scores and leaderboards.

## Decisions

**A local app, not a hosted site or an editor extension.** A maintainer needs the real tools, so installing Rust is lesson one, not a barrier. A hosted site would need a compile sandbox and couldn't offer a real repository to work in; an editor extension would tie the product to one editor. Challenges are plain cargo projects, so other front ends remain possible.

**One binary.** The engine is a Rust program that serves the web UI, watches the learner's files, runs the checks and saves progress. The front end and the challenges are built into it, so the learner needs nothing but Rust.

**Four panels: problem, editor, runner, tutor.** The in-page editor is there so a challenge can be done without leaving the page; the workspace is an ordinary folder, so the learner's own editor works just as well and the two stay in sync.

**The tutor is Claude Code, run headless.** It uses the learner's own Claude Code login, reads the real files in the workspace, and is limited to reading and searching: no edits, no shell. The app controls its brief, which includes the reference solution marked as not to be revealed. Without Claude Code installed, everything else still works. An embedded terminal running an unrestricted agent was rejected, because it would simply solve the challenge.

**Stages unlock in order; nothing is secret.** Each stage has its own test file, copied into the workspace when the stage unlocks. A challenge is passed when its core stage is done and mastered when all four are. Giving up on a stage shows its walkthrough and unlocks the next. The solutions are on the learner's disk inside the binary's data; unlocking is honour-based.

**Checks beyond tests.** Most stages are checked by their tests, but a stage can also run another test file (one the learner writes, or one with a cargo feature turned on), require clean clippy and rustfmt, passing doc tests, unit tests in the library, a regression test the learner writes that must fail on the original code, an answer file, a `source` check that the code uses (or avoids) a particular construct, a `miri` run that finds no undefined behaviour, or a `deny` check that cargo-deny passes the workspace's `deny.toml`. Those last two are skipped where Miri or cargo-deny isn't installed, so neither decides a pass on its own. A challenge can also ship its repository's past as patches, which the app replays into real commits when the workspace is made, for bisecting, rebasing or finding a secret in an old commit. [authoring.md](authoring.md) has the details.

**Every challenge is verified.** `rusty verify` checks that each starter fails in the way its kind says it should, that the reference solution passes every stage, and that the solution is clippy- and rustfmt-clean. It also fails a `source` check that already passes on the starter, and a level marked ready that has a topic with no challenge or no reading links.

**Levels open when they are complete.** A level is greyed out until every topic planned for it has a challenge and reading links.

**Two ways to run it without installing Rust.** A container image with the toolchain and Claude Code in it, and a Helm chart that runs the image, are both published to ghcr.io with each release under one version number.

**The repo keeps itself honest.** CI runs rustfmt, clippy with the pedantic group and `-D warnings`, the engine's tests, `rusty verify` on every challenge, cargo-deny, a check that the committed `web/dist` matches a fresh build, a lint of the chart, and CodeQL scans the code. [CONTRIBUTING.md](../CONTRIBUTING.md) says what each check is for.

## Challenge kinds

`write` (implement from a brief), `fix-compile` (make broken code compile), `fix-bug` (compiles, tests fail), `refactor` (working but clumsy code), `extend` (add a feature to a small crate), `issue` (a mini-repository with a written bug report). The mix shifts from mostly `write` and `fix-compile` early to mostly `extend` and `issue` late. A seventh kind, `capstone`, is reserved for the guided real-project issue below; no challenge uses it yet.

## Not built yet

- A capstone that guides the learner through a real "good first issue" on a real project.
- A tutor that calls the API directly, without Claude Code. (Claude Code itself can run on an API key.)
- Windows is untested.
