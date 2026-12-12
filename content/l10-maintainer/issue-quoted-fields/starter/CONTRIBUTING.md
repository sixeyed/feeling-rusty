# Contributing to sepval

Thanks for helping. The library is small on purpose, and these few rules keep it that way.

## Before you open a pull request

1. **Every fix comes with a test.** A bug fix must include a test that fails without the fix and passes with it. Put it in the `tests/` file for the area, or a new file if none fits. Name tests after the behaviour, not the issue number: `doubled_quotes_are_one_literal_quote`, not `test_issue_87`.
2. **No new dependencies.** `[dependencies]` in `Cargo.toml` is empty and stays empty. Dev-dependencies need a very good reason too.
3. **Add a changelog entry.** Anything a user could notice goes in `CHANGELOG.md` under `## [Unreleased]`, beneath the right heading (`### Added`, `### Changed` or `### Fixed`; add the heading if it isn't there yet). One bullet per change, written for users of the library: say what was wrong from their side, not which function you edited. Don't touch the sections for versions that are already released, and don't bump the version number; that happens at release time.
4. **Keep it clean.** CI runs all three of these and all three must pass:

   ```
   cargo test
   cargo clippy --all-targets -- -D warnings
   cargo fmt --check
   ```

   If clippy complains about code you didn't write, fix it anyway as part of your change. A newer toolchain sometimes adds lints, and we would sooner have a clean tree than an argument about whose warning it is.

## Style

- Keep fixes small and in the place the problem actually is. If you find yourself adding a special case far from the cause, look again.
- Public items have doc comments. Private helpers get a one-line comment saying what they are for.
- Don't change public signatures in a patch release unless the bug cannot be fixed any other way.

## Reporting bugs

A sample input, what you expected, what you got and the version number are usually enough. If you can't share the data, describe its shape and size.
