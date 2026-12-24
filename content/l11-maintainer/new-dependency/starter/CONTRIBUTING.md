# Contributing to hourline

Thanks for helping. hourline is small, and these rules are how it stays easy to work on. Most of them exist because we once did the opposite.

## Choosing something to work on

- **Pick an issue that is ready.** An issue is ready when a maintainer has confirmed it (for a bug, reproduced it), nobody is assigned to it, and nothing on it is waiting for a decision or for more information. `help wanted` means we would welcome a pull request, but read the comments as well as the labels.
- **Say you're taking it.** Comment on the issue before you start, so that two people don't do the same work. A maintainer will assign it to you.
- **`needs decision` means wait.** We'll say on the issue when the design is settled. A pull request that picks a design for us will probably be closed.
- **Big issues get split first.** If an issue is labelled `epic`, or a maintainer says it needs breaking down, help with the plan on the issue rather than opening one large pull request.

## Before you open a pull request

1. **Fix it where the mistake is.** If the output is wrong because a function further down gives a wrong answer, fix that function, not the code that prints its answer. A workaround where the symptom shows leaves the cause for the next person to trip over.
2. **Bring the callers along.** If your change alters what a public function returns, find everything in the workspace that calls it (`hourline-report` and `hourline-cli` both use `hourline-core`) and check each one still does the right thing. Fix the ones that don't in the same pull request.
3. **Every fix comes with a test.** A bug fix must include a test that fails without the fix and passes with it, through the public API. Put it in the `tests/` file for the area, or a new one. Name tests after the behaviour they protect, not the issue: `minutes_only_amounts_parse`, not `test_issue_57`.
4. **Add a changelog entry.** Anything a user could notice goes in `CHANGELOG.md` under `## [Unreleased]`, beneath `### Added`, `### Changed` or `### Fixed` (add the heading if it isn't there). One bullet per change, written for people who use hourline: say what was wrong from their side, not which function you edited, and end the bullet with the issue's number in brackets, like `(#57)`. Don't touch the sections for released versions, and don't change the version number; that happens at release time.
5. **No new dependencies** without agreeing it on an issue first. hourline is built into other people's programs, and they inherit everything it depends on, so a dependency we agree to must meet all of these:

   - **A licence from this list:** MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC or Zlib. Where a crate offers a choice, one of its choices must be on the list. Nothing copyleft: a GPL crate would put its terms on every program that uses hourline.
   - **From crates.io:** no other registry, and no git repositories.
   - **Read before it's taken:** a build script or a procedural macro runs on every contributor's machine and in CI, with their permissions, so somebody reads it first. `unsafe` code gets a second look, and so does a crate whose name is one letter away from a better-known one.

   An agreed dependency is copied into `vendor/` and used as a path dependency, so that a build never needs the network; the root `Cargo.toml` keeps `vendor/` out of the workspace.

6. **Keep the public API compatible.** The three crates are published, and other people's code calls them. In a minor release, add rather than change: a new function, a new optional setting. To retire something, deprecate it first and remove it in the next major version.
7. **Keep CI green.** CI runs these, and all of them must pass:

   ```
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo test -p hourline-report --no-default-features
   cargo +1.74 check --workspace --all-targets
   ```

   If clippy complains about code you didn't write, fix it anyway as part of your change; don't silence it with `#[allow]`. A newer toolchain adds lints from time to time, and a clean tree is easier than an argument about whose warning it is.

   The minimum supported Rust version is 1.74, set once as `rust-version` in `[workspace.package]`. Don't use anything from a newer standard library, and don't raise it without agreeing it on an issue.

## Commits and pull requests

- **One change per commit**, with a subject line of the form `area: What the commit does (#57)`: the area is `core`, `report`, `cli`, `docs` or `ci`; the summary starts with a capital letter and a verb in the imperative, has no full stop, and keeps the whole line within 72 characters. The issue number goes at the end when there is one.
- **Rebase, don't merge.** If `main` has moved on, rebase your branch onto it. We keep a linear history, so a pull request with merge commits in it will be asked to rebase.
- **Describe the pull request** under four headings: *What changed*, *Why*, *How it was tested*, and a last line `Closes #57`.
- **Never commit a secret.** No keys, tokens or passwords in the code, the tests or the history. Configuration that needs one reads it from the environment.

## Reporting bugs

The version, the command you ran, a cut-down timesheet that shows the problem, what you expected and what you got. If you can't share your timesheet, describe its shape: how many entries, which features of the format it uses.
