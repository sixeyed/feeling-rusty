Two days ago you opened pull request #171 on `hourline`, the plain-text timesheet tool: a new command, `hourline tags`, for issue #167. CI is red on four jobs, and nashdown, one of the maintainers, won't review it until it's green. Your workspace is the repository with your branch checked out. `PR.md` is the pull request's page: the checks, your description, the issue and nashdown's comment. `ci-logs/` holds the log of each failing job, and `.github/workflows/ci.yml` is what CI runs. Nothing here can run GitHub Actions, and you don't need it to: every job is a handful of cargo commands, and you can run each one in your own workspace. Read the log, run the job's command until you see the same failure, and fix what it found, not the job.

<!-- stage: core -->
Make the lint job pass.

**Reading a workflow.** A workflow is a list of jobs, and each job a list of steps. A step with `run:` is a shell command, run at the root of a fresh checkout. Here is the shape, from a project that isn't this one:

```yaml
jobs:
  build:
    name: Build
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo build --release
```

Jobs run in parallel, each on a machine of its own. Inside a job the steps run in order, and once one fails the rest are skipped. So a log shows the first thing that went wrong in each job, and there may be more behind it. Open `.github/workflows/ci.yml`, find the `lint` job, and run its two `run:` commands yourself from the root of the workspace.

**The commands.**

- `cargo fmt --all --check` formats nothing. It prints the change rustfmt would make to each file, as a diff headed `Diff in <file>:<line>:`, and exits with 1; on formatted code it prints nothing. `cargo fmt --all` makes the changes.
- `cargo clippy --workspace --all-targets -- -D warnings` lints every crate in the workspace (`--workspace`), their tests included (`--all-targets`). Everything after `--` goes to the linter, and `-D warnings` turns every warning into an error. Run it without `-- -D warnings` and you see the same complaints as warnings, and the command succeeds. That is how they reach CI unnoticed.

The lint job's log, `ci-logs/lint.log`, begins:

```
Run cargo fmt --all --check
Diff in /home/runner/work/hourline/hourline/crates/hourline-cli/src/args.rs:160:
     while let Some(arg) = args.next() {
         match arg {
             "--format" => format = value(&mut args, arg)?.parse().map_err(invalid)?,
-            option if option.starts_with("--") => return Err(usage(&format!("`tags` takes only --format, not `{option}`"))),
+            option if option.starts_with("--") => {
```

and ends `Skipped: an earlier step failed.` for the clippy step. So clippy has never run on your branch in CI. Run it yourself. Each of its errors looks like this one, with the lint's name in the `note:` line:

```
error: unneeded `return` statement
  --> crates/hourline-report/src/tags.rs:54:5
   |
54 |     return totals;
   |     ^^^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_return
   = note: `-D clippy::needless-return` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::needless_return)]`
```

Clippy stops at the first crate it can't finish. `hourline-report` is checked before `hourline-cli`, which depends on it, so after you fix one crate's errors another crate's can appear. Run it until it's clean. Every error carries a `help: to override -D warnings` line. That help is for code where the lint is wrong. Here the lints are right, and nashdown has said no `#[allow]`.

**What's checked.**

- The `fmt` check runs `cargo fmt --check`, which covers every crate in the workspace. The `clippy` check runs `cargo clippy --all-targets -- -D warnings` from the root. It lints the three crates' code and the root's tests, but not each crate's own tests, which the lint job's `--workspace` command does lint, so run that one.
- `tests/core.rs` runs `hourline tags` on a small timesheet, as text and as Markdown, so the command must still work.
- The `lint` job is still in `ci.yml` with both its commands, and nothing in the workflow has `continue-on-error:` or `if:`.
- Nothing is switched off. No `#[allow(clippy::...)]`, `#[expect(clippy::...)]`, `allow(warnings)`, `allow(unused...)`, `allow(dead_code)`, `allow(rustdoc...)`, `cfg(clippy)` or `#[rustfmt::skip]` in the crates, no manifest that sets a lint to `"allow"`, and no `clippy.toml`, `rustfmt.toml` or `.cargo/` folder in the project.

<!-- stage: stretch1 -->
Make the feature-matrix job pass.

**Features.** A crate's optional parts sit behind features, and `--no-default-features` builds it without the ones it has on by default. Code that only exists with a feature is marked `#[cfg(feature = "...")]`, and so must everything that names it. In a project that isn't this one:

```rust
pub enum Output {
    Plain,
    #[cfg(feature = "json")]
    Json,
}

fn write(output: Output) -> String {
    match output {
        Output::Plain => plain(),
        #[cfg(feature = "json")]
        Output::Json => json(),
    }
}
```

Build without `json` and `Output::Json` doesn't exist, so a line that names it without the same `#[cfg]` doesn't compile. Tests and a plain `cargo build` use the default features, so code like that passes them both. That's why CI builds with the features off as well. hourline's CSV output is the `csv` feature, on by default (the README's *Installing* section says so).

The `features` job's second step fails. From `ci-logs/features.log`, run on your branch as you pushed it, before formatting:

```
Run cargo build -p hourline-cli --no-default-features
   Compiling hourline-cli v0.4.0 (/home/runner/work/hourline/hourline/crates/hourline-cli)
error[E0599]: no variant, associated function, or constant named `Csv` found for enum `Format` in the current scope
  --> crates/hourline-cli/src/commands.rs:95:119
   |
95 | ...ags_markdown(&totals), Format::Csv => tags_csv(&totals) };
   |                                   ^^^ variant, associated function, or constant not found in `Format`
```

Run the same command. Your formatting moved the line, so the line number you get won't match. Once it builds, a build without CSV may still warn that something is never used (`` warning: function `...` is never used ``). The job doesn't fail on a warning, and no check here does either, but a maintainer would ask you to deal with it, and the fix is the same kind as the error's. The job's third step, `cargo test --workspace --all-features`, will keep failing on `crates/hourline-cli/tests/tags.rs` after this stage: that is the test job's failure too, and stretch 3 deals with it, so don't chase it now.

**What's checked.** `tests/stretch1.rs` runs twice: once with the default features, and once with `--no-default-features`, which turns CSV off in every crate here because the root depends on the other two with `default-features = false`. It checks that:

- `hourline tags` writes text and Markdown in both builds;
- with CSV, `--format csv` writes `tag,entries,minutes,hours` and a row for each tag;
- without CSV, `hourline tags --format csv` fails with exit code 2 and `this build of hourline has no csv output: build it with the `csv` feature`, and `report --format csv` fails too;
- the `csv` features are as they were: on by default and optional in `hourline-report` and `hourline-cli`, the root's dependencies still `default-features = false`, and `Format::Csv` still exists only with the feature;
- the `features` job still runs its three commands;
- nothing is switched off, as in the core stage.

Everything from the core stage must still pass.

<!-- stage: stretch2 -->
Make the msrv job pass.

**The minimum supported Rust version.** `rust-version` in `Cargo.toml` is a promise to the people who use your crates: it builds with this Rust and anything newer. Cargo refuses to build a crate on a toolchain older than its `rust-version`. Nothing stops the code from using something newer, though, and then the promise is broken. `CONTRIBUTING.md` says hourline's is 1.74, and that it isn't raised without agreeing it on an issue first.

The usual way to keep the promise is a CI job that installs the old toolchain and builds with it, and hourline's `msrv` job ends with that: `rustup toolchain install 1.74`, then `cargo +1.74 check --workspace --all-targets`. Before those, it takes a quick first look that needs nothing installed: clippy's `incompatible_msrv` lint, which knows which Rust version each standard-library item became stable in. On a crate that isn't this one, with `rust-version = "1.70"`:

```
error: current MSRV (Minimum Supported Rust Version) is `1.70.0` but this item is stable since `1.82.0`
 --> src/lib.rs:3:11
  |
3 |     limit.is_none_or(|limit| count <= limit)
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Clippy normally takes the version from `rust-version`. The msrv job sets `CLIPPY_CONF_DIR=.github/msrv`, which makes clippy read `.github/msrv/clippy.toml`, holding `msrv = "1.74"`. A version set there takes the place of the one in `Cargo.toml`, so that step holds the code to 1.74 whatever `Cargo.toml` says. `-A clippy::all -D clippy::incompatible_msrv` then switches off every clippy lint but that one, and makes it an error; rustc's own warnings stay on. In `ci-logs/msrv.log` that step fails, and the two 1.74 steps after it show as skipped:

```
warning: the MSRV in `clippy.toml` and `Cargo.toml` differ; using `1.74.0` from `clippy.toml`
...
error: current MSRV (Minimum Supported Rust Version) is `1.74.0` but this item is stable since `1.77.0`
  --> crates/hourline-report/src/tags.rs:43:25
   |
43 |     for group in tagged.chunk_by(|a, b| a.0 == b.0) {
   |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Read both lines. You can't run the 1.74 steps here, and you don't need to: the first step finds this, and it needs only the clippy you have. To run that step's command in bash or zsh, put the variable in front of it: `CLIPPY_CONF_DIR=.github/msrv cargo clippy --workspace --all-targets -- -A clippy::all -D clippy::incompatible_msrv`. In PowerShell, set `$env:CLIPPY_CONF_DIR = ".github/msrv"` first, and remove it afterwards with `Remove-Item Env:CLIPPY_CONF_DIR`.

**What's checked.**

- `tests/stretch2.rs` checks that `[workspace.package]` has `rust-version = "1.74"`, that every package takes `rust-version.workspace = true` and sets no version of its own, and that the msrv job and `.github/msrv/clippy.toml` are unchanged.
- `hourline tags` still lists tags in alphabetical order, with the right counts and times, on a timesheet with eight of them.
- Nothing is switched off, as in the core stage, and no `#![clippy::msrv]` attribute either.
- The `clippy` check runs `cargo clippy --all-targets -- -D warnings` with the `rust-version` in `Cargo.toml`, so `incompatible_msrv` sees what the msrv job's first step sees, once the two agree. The tests check that the job still has that step and both 1.74 steps.

**Not checked: Rust 1.74 itself.** Nothing here installs Rust 1.74, so the job's last two steps never run here. The lint knows about the standard library only. Syntax, language features and Cargo features newer than 1.74 would get past it, and CI's `cargo +1.74 check` would catch them.

Everything from the earlier stages must still pass.

<!-- stage: stretch3 -->
Make the test job pass, then add the job nashdown asked for.

**`cargo test` and `cargo test --workspace`.** Your description says `cargo test` passes, and it does. At the root of this workspace, though, plain `cargo test` runs only the root package's tests, and CI runs `cargo test --workspace`, which adds every crate's own tests. `ci-logs/test-ubuntu-latest.log` shows what happened there:

```
     Running tests/tags.rs (target/debug/build/hourline-cli/46eaa6e28005358f/out/tags-46eaa6e28005358f)

running 2 tests
test lists_the_samples_tags ... FAILED
test lists_tags_alphabetically_with_their_totals ... FAILED

failures:

---- lists_the_samples_tags stdout ----

thread 'lists_the_samples_tags' (989) panicked at crates/hourline-cli/tests/tags.rs:32:9:
hourline tags samples/november.hours: cannot read samples/november.hours: No such file or directory (os error 2)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- lists_tags_alphabetically_with_their_totals stdout ----

thread 'lists_tags_alphabetically_with_their_totals' (988) panicked at crates/hourline-cli/tests/tags.rs:63:9:
expected #meeting with 30m, got `#admin    1 entry     30m`
```

The macOS log fails on the same two tests, with a different tag in the second one's message. Run `cargo test --workspace`. Without `--no-fail-fast` it stops after the first test binary that fails, so add that flag to see everything. `cargo test -p hourline-cli --test tags` runs just this one file.

Two things to know while you read the tests:

- **Where a test runs.** Cargo runs each crate's tests with the crate's own folder as the current directory, wherever you ran `cargo test` from. A relative path in a test is read from there. To find a file by its place in the project, start from `env!("CARGO_MANIFEST_DIR")`, the crate's folder at build time, as in `Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/empty.txt")` in some other crate. The root's own `tests/cli.rs` reads the sample that way.
- **A test that changes its mind.** Run a test a few times and compare the messages, not only the result. If it says something different each time, it depends on something that changes between runs. The Linux and macOS logs already disagree: one expected `#meeting`, the other `#review`. In bash or zsh: `for run in 1 2 3 4 5; do cargo test -q -p hourline-cli --test tags 2>&1 | grep expected; done`. In PowerShell: `1..5 | ForEach-Object { cargo test -q -p hourline-cli --test tags 2>&1 | Select-String expected }`. One thing that changes between runs in Rust is a `HashMap`'s order. Its documentation calls the order arbitrary, and each map's hasher is seeded at random, so the same keys come out in a different order from one run to the next.

**The missing job.** nashdown's comment asks for one more job: `CONTRIBUTING.md` lists the commands CI runs, and one of them has no job in `ci.yml`. Add a job that runs it, in the same form as the others. Put an environment variable in a job's `env:` map, which applies to every step of that job:

```yaml
  release:
    name: Release build
    runs-on: ubuntu-latest
    env:
      RUSTFLAGS: -C target-cpu=native
    steps:
      ...
```

Run the command yourself before you rely on the job, and fix what it finds.

**What's checked.** Some of `tests/stretch3.rs` runs cargo in your workspace, so it takes a few seconds:

- `cargo test --workspace` passes (leaving out the root package, whose tests are the ones running), with both tests in `crates/hourline-cli/tests/tags.rs` run and passing, not ignored;
- `cargo test -p hourline-cli --test tags` passes four more times running;
- `tags.rs` still has both tests and still reads `samples/november.hours`, it names no path that exists on only one machine, and there's no copy of the timesheet anywhere under `crates/`;
- the test job still runs `cargo test --workspace` on Linux, macOS and Windows;
- a job runs `cargo doc` with `--workspace` and `--no-deps`, with `RUSTDOCFLAGS` set to `-D warnings` in that job or for the whole workflow;
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` passes;
- nothing is switched off, as in the core stage, `#[allow(rustdoc::...)]` included.

**Not checked.** The workflow is read as text, not run, so nothing tells you whether GitHub would accept your new job, and a line that only mentions the command, without running it, would pass. Keep to the form the other jobs use. Escaping the broken link's brackets instead of fixing the link passes too, and a maintainer would ask for the link: it's how a reader of the docs gets from the command to the function that does the counting. And nothing can tell whether `tags.rs` still asserts as much as it did. A test cut down until it can't fail would pass here, and a reviewer would send it back.

Everything from the earlier stages must still pass.
