<!-- stage: core -->
CI ran on a clean machine with two commands you can run yourself. Run them in the order the job does, and run them again after every fix: the log only showed you the first one failing.

---

rustfmt can make its own changes, and clippy says what it wants in the `help:` line under each error. The one `help:` to ignore is the one that offers `#[allow(...)]`. Clippy stops at the first crate that fails, so a clean `hourline-report` can let `hourline-cli`'s errors through.

---

The formatting is in the two files of `hourline-cli` that the pull request changed. The lints are in `crates/hourline-report/src/tags.rs` and `crates/hourline-cli/src/commands.rs`. Each is a small change of the kind clippy's help line describes, and none of them changes what the code does.

<!-- stage: stretch1 -->
Something in the new code names part of the CSV feature as if it were always there. The build without the feature is the only one that notices.

---

`#[cfg(feature = "csv")]` goes on everything that exists only with the feature, and on everything that uses those things. `render/mod.rs` already shows how a `match` on `Format` deals with `Csv`.

---

In `tags` in `crates/hourline-cli/src/commands.rs`, the `match` has an arm that only makes sense with CSV. Gate that arm, then build without the feature again and look at what's left unused.

<!-- stage: stretch2 -->
The msrv job and the lint job disagree about which version of Rust the code is for. The warning above the error in the msrv log says where each one gets its version from.

---

A pull request that changes `rust-version` to make clippy quiet has broken the promise, not kept it. Put the promise back as `CONTRIBUTING.md` states it, and then `incompatible_msrv` fires in an ordinary `cargo clippy` too. The lint's message gives the version the item arrived in.

---

The version is in `[workspace.package]` in the root `Cargo.toml`. In `tag_totals` in `crates/hourline-report/src/tags.rs`, the grouping needs another way to collect each tag's entries together, using only what Rust 1.74 has. The rest of the project uses one of the standard library's ordered collections for this kind of job.

<!-- stage: stretch3 -->
The two failing tests fail for different reasons. One fails the same way every time, on every machine. The other fails on nearly every run, with a different tag in its message each time. Compare the two logs' messages, then run the file a few times and compare yours.

---

For the first: where is the current directory when cargo runs a crate's tests, and where is `samples/`? For the second: the expected values are kept in a collection that doesn't keep an order. For the job: compare `CONTRIBUTING.md`'s list with the jobs in `ci.yml`, one command at a time.

---

Both fixes are in `crates/hourline-cli/tests/tags.rs`. In `lists_the_samples_tags`, build the path from the crate's folder, as `tests/cli.rs` at the root does. In `lists_tags_alphabetically_with_their_totals`, keep the expected pairs in something that keeps the order you wrote them in. The new job sits beside the others in `ci.yml`. Run its command locally, and the doc comment it complains about is in `crates/hourline-cli/src/args.rs`.
