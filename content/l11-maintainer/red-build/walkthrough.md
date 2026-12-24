<!-- stage: core -->
The lint job failed on its first step, so the log only tells part of the story. That's usual. A job stops at the first step that fails, and the clippy step never ran. Locally, take the job's commands in order:

```
cargo fmt --all --check     # the diff: args.rs and commands.rs in hourline-cli
cargo fmt --all             # rustfmt makes the change
cargo clippy --workspace --all-targets -- -D warnings
```

Clippy finds two problems in `hourline-report`, a redundant field name and a needless `return`, and stops there. Fix them and run it again, and two more turn up in `hourline-cli`, which couldn't be checked until the crate it depends on was. They are a `len() == 0` and a `to_string()` inside `format!` arguments:

```rust
// crates/hourline-report/src/tags.rs
        totals.push(TagTotal {
            tag: group[0].0.clone(),
            entries: group.len(),
            total,
        });
    }
    totals
}

// crates/hourline-cli/src/commands.rs
    if totals.is_empty() {
// ...
            row.total,
```

None of these is a bug, and that's the point of a lint gate. On your machine they were warnings, and `cargo build` and `cargo test` succeed with warnings. CI's `-D warnings` makes them errors, so the project stays at zero warnings, and a new warning, which may well be a bug, stands out instead of joining forty others.

What a maintainer won't accept is anything that makes the gate quieter rather than the code cleaner. That means an `#[allow]` on the function, a `#![allow(clippy::all)]` at the top of the crate, a `[lints]` table, a `clippy.toml` that raises a threshold, a `#[rustfmt::skip]`, or `continue-on-error: true` on the job. Each turns the job green and leaves the warning, and the next person meets the same warning in code they didn't write. `CONTRIBUTING.md` asks you to fix them even when they aren't yours, because a newer clippy adds lints from time to time and a clean tree is cheaper than an argument.

Run the lint job's own `--workspace` command, not just the check's. Clippy from the root doesn't lint each crate's own tests, and CI does.

<!-- stage: stretch1 -->
The error names the line: the `match` in `tags` has an arm for `Format::Csv`, and without the `csv` feature that variant doesn't exist. `render/mod.rs` shows how the project handles that. `Csv` and every arm and function that mentions it carry `#[cfg(feature = "csv")]`. Do the same here:

```rust
    let text = match format {
        Format::Text => tags_text(&totals),
        Format::Markdown => tags_markdown(&totals),
        #[cfg(feature = "csv")]
        Format::Csv => tags_csv(&totals),
    };

/// The tags as CSV, with the tag's name alone and the time in minutes and
/// decimal hours, as `--format csv` writes a report.
#[cfg(feature = "csv")]
fn tags_csv(totals: &[TagTotal]) -> String {
```

Gating the arm alone builds, then warns that `tags_csv` is never used. The function needs the attribute too. Nothing else is needed for `--format csv` in a build without CSV: `Format`'s `FromStr` already refuses `csv` with `FormatError::NotBuilt`, so the command fails at the command line with the message the tests look for, before `tags` is reached.

The `match` stays exhaustive in both builds. Without the feature, `Format` has two variants and there are two arms. A `_ =>` arm would have built as well, and it would quietly take in any format added later.

The shortcuts all remove the feature instead of respecting it: the `#[cfg]` taken off `Format::Csv`, `csv` made unconditional, or `default-features = false` taken out of the root's dependencies so that `--no-default-features` stops reaching the members. The tests catch each of them, because CSV must really be missing in the run without default features.

The job exists because nothing else builds the code with the features off. The Cargo Book's *Features* chapter puts it this way: "By default, tests, docs, and other tooling such as Clippy will only run with the default set of features". It lists "with / without default features" among the common configurations to test. A tool such as `cargo-hack` can try every combination. hourline has one feature, so two builds cover it.

<!-- stage: stretch2 -->
The warning above the error says what happened: "the MSRV in `clippy.toml` and `Cargo.toml` differ". Your branch changed `[workspace.package]`'s `rust-version` from 1.74 to 1.77. Clippy on your machine had warned that `slice::chunk_by` is stable only since 1.77, and raising the version made the warning go away. It also broke the promise to everyone on Rust 1.74 to 1.76, and `CONTRIBUTING.md` says the version isn't raised without agreeing it on an issue first. The msrv job's first step reads 1.74 from `.github/msrv/clippy.toml` for this reason: changing `Cargo.toml` doesn't move what CI holds the code to. Its later steps build with Rust 1.74 itself, and the Cargo Book says that "when your package is compiled on an unsupported toolchain, Cargo will report that as an error", so your 1.77 would have stopped them too.

So put 1.74 back first. Then the ordinary clippy run shows the same error as the msrv job, and the code needs another way to group the tags. hourline uses `BTreeMap` wherever it collects things by key, and a `BTreeMap` iterates in key order, which is the alphabetical order `tags` promises:

```rust
pub fn tag_totals(sheet: &Timesheet) -> Vec<TagTotal> {
    let mut totals: BTreeMap<&Tag, (usize, Duration)> = BTreeMap::new();
    for entry in sheet.entries() {
        for tag in &entry.tags {
            let (entries, total) = totals.entry(tag).or_default();
            *entries += 1;
            *total += entry.duration();
        }
    }
    totals
        .into_iter()
        .map(|(tag, (entries, total))| TagTotal {
            tag: tag.clone(),
            entries,
            total,
        })
        .collect()
}
```

`BTreeMap::entry` and `or_default` have been stable far longer than 1.74. A `HashMap` would compile here too, and its order changes from one run to the next, so the eight-tag test would fail.

`incompatible_msrv` knows only the standard library. Each item there carries the version it became stable in, and the lint compares that with the MSRV. A real old toolchain catches more: newer syntax, a newer Cargo manifest key, a lint that doesn't exist yet. That's why hourline's job goes on to install it (`rustup toolchain install 1.74`, then `cargo +1.74 check --workspace --all-targets`). The lint comes first because it's quick and you can run it yourself with nothing installed; the check here uses it for the same reason. Tools such as `cargo-msrv` can find a crate's real minimum.

<!-- stage: stretch3 -->
The log names two failures, and they have different causes.

`lists_the_samples_tags` can't find `samples/november.hours`. The Cargo Book's page for `cargo test` says the working directory for each test "is set to the root directory of the package the test belongs to". For this file, that's `crates/hourline-cli`, where there is no `samples/`. Plain `cargo test` at the root never runs this file, which is why it passed for you. Copying the sample into the crate would pass too, and leave two copies to drift apart. An absolute path works on one machine. Build the path from the crate's folder instead:

```rust
let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/november.hours");
let output = hourline(&["tags", sample.to_str().expect("a UTF-8 path")], "");
```

`lists_tags_alphabetically_with_their_totals` fails on nearly every run, with a different tag in its message each time. The code's output is sorted; the test isn't. It zips the output's lines with a `HashMap`, whose iteration order is arbitrary and changes with each run's random seed. A list keeps the order it's written in:

```rust
let expected = [
    ("#admin", "30m"),
    ("#bug", "2h 00m"),
    // ...
    ("#travel", "3h 00m"),
];
for (line, (tag, time)) in output.lines().zip(expected) {
```

A test that fails now and then is the most expensive kind. People learn to re-run it, and then stop believing red builds at all. `#[ignore]` hides it and fixes nothing.

The missing command is the documentation build. `RUSTDOCFLAGS="-D warnings"` makes rustdoc's warnings errors, as `-D warnings` does for clippy, and running it finds a broken link in `Command::Tags`'s doc comment. `tag_totals` isn't in scope in `args.rs`, so give the link its full path:

```rust
    /// `hourline tags`: every tag, with its entries and their time, as
    /// [`hourline_report::tag_totals`] counts them.
```

```yaml
  docs:
    name: Documentation
    runs-on: ubuntu-latest
    env:
      RUSTDOCFLAGS: -D warnings
    steps:
      - uses: actions/checkout@v4
      - run: rustup toolchain install stable --profile minimal
      - run: cargo doc --workspace --no-deps
```

Run a new gate locally before you add it. A check nobody has run usually has something waiting for it.
