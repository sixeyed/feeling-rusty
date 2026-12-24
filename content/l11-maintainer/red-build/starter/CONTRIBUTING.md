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
5. **No new dependencies** without agreeing it on an issue first. Every crate's `[dependencies]` holds only the other hourline crates, and that is on purpose.
6. **Keep the public API compatible.** The three crates are published, and other people's code calls them. In a minor release, add rather than change: a new function, a new optional setting. To retire something, deprecate it first and remove it in the next major version.
7. **Keep CI green.** CI runs these, and all of them must pass:

   ```
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo test -p hourline-report --no-default-features
   cargo build -p hourline-cli --no-default-features
   cargo test --workspace --all-features
   CLIPPY_CONF_DIR=.github/msrv cargo clippy --workspace --all-targets -- -A clippy::all -D clippy::incompatible_msrv
   RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
   ```

   If clippy complains about code you didn't write, fix it anyway as part of your change; don't silence it with `#[allow]`. A newer toolchain adds lints from time to time, and a clean tree is easier than an argument about whose warning it is.

   The minimum supported Rust version is 1.74, set once as `rust-version` in `[workspace.package]`, and again in `.github/msrv/clippy.toml` for CI. Don't use anything from a newer standard library, and don't raise it without agreeing it on an issue. We don't install Rust 1.74 in CI: clippy's `incompatible_msrv` lint knows which version each standard-library item arrived in, and the `msrv` job runs it against 1.74 whatever `Cargo.toml` says.

## Commits and pull requests

- **One change per commit**, with a subject line of the form `area: What the commit does (#57)`: the area is `core`, `report`, `cli`, `docs` or `ci`; the summary starts with a capital letter and a verb in the imperative, has no full stop, and keeps the whole line within 72 characters. The issue number goes at the end when there is one.
- **Rebase, don't merge.** If `main` has moved on, rebase your branch onto it. We keep a linear history, so a pull request with merge commits in it will be asked to rebase.
- **Describe the pull request** under four headings: *What changed*, *Why*, *How it was tested*, and a last line `Closes #57`.
- **Never commit a secret.** No keys, tokens or passwords in the code, the tests or the history. Configuration that needs one reads it from the environment.

## Reporting bugs

The version, the command you ran, a cut-down timesheet that shows the problem, what you expected and what you got. If you can't share your timesheet, describe its shape: how many entries, which features of the format it uses.
