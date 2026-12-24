nashdown has asked you to review pull request #190 on `hourline`, the plain-text timesheet tool. It does what issue #186 asked, a rule above the total in the text report, and to draw it, it adds one crate to `hourline-report`. `REVIEW.md` holds the pull request, its description and the conversation so far, and CONTRIBUTING.md's rule 5 is the project's policy for dependencies. The workspace is the pull request's branch, with everything it adds: the crates it depends on are copied into `vendor/`, as rule 5 says they should be.

**`vendor/` is other people's code.** Every stage has a test that compares each file under `vendor/` with what the pull request brought, and fails if anything there has been changed, added or removed. A review reads those crates and decides about them; it doesn't edit them. `git diff -- vendor` shows what you've changed there, and `git checkout -- vendor` puts it back.

<!-- stage: core -->
Before anyone reads a line of the new code, find out how much of it there is. nashdown's first questions are: how many crates does the pull request add, is any crate there twice, and if so, what brings in the second copy?

`cargo tree` prints the dependency graph of the package you run it in, one package to a line, with its version and where it comes from. Here it is on another project, a `kitchen` crate with two dependencies of its own:

```
$ cargo tree
kitchen v0.1.0 (/home/sam/kitchen)
├── kettle v1.2.0 (/home/sam/kitchen/vendor/kettle)
└── teapot v0.4.0 (/home/sam/kitchen/vendor/teapot)
    ├── cosy v2.0.3 (registry `larder`)
    └── kettle v0.9.1 (/home/sam/kitchen/vendor/kettle-0.9.1)
```

A package can appear on more than one line. `cargo help tree` says what `(*)` after a package means: it has been "de-duplicated", because "the dependencies for the package have already been shown elsewhere in the graph, and so are not repeated". So a package with dependencies of its own is marked when it comes round again, and one with none can simply appear twice, with no mark. Two more forms answer the other questions. `cargo tree -d` (`--duplicates`) lists only the crates present in more than one version, each with what depends on it; `cargo tree -i <package>` (`--invert`) turns the tree upside down to show the path from one package back to yours. Where a name has two versions, `cargo tree -i kettle` stops with ``error: specification `kettle` is ambiguous`` and lists the two; give it one of them, as `name@version`:

```
$ cargo tree -i kettle@0.9.1
kettle v0.9.1 (/home/sam/kitchen/vendor/kettle-0.9.1)
└── teapot v0.4.0 (/home/sam/kitchen/vendor/teapot)
    └── kitchen v0.1.0 (/home/sam/kitchen)
```

`cargo tree --prefix none` prints the same packages without the drawing, one to a line, which is easier to count: count each different line once, reading a line with `(*)` at the end as the same as the line without it. Run them at the root of the workspace.

Write each answer in a file next to `Cargo.toml`. A check compares each file with its answer, ignoring case and the spaces and line breaks around it:

- `ADDED.txt`: how many packages the pull request adds to hourline's graph, in digits. Count every package `cargo tree` shows that isn't one of hourline's own four (the workspace root, `hourline-core`, `hourline-report` and `hourline-cli`), each name and version once. A crate in two versions counts twice, since cargo builds it twice. `kitchen`'s answer would be 4.
- `TWICE.txt`: the name of the crate that is now in the graph in two versions, without a version.
- `SECOND.txt`: the name of the crate that depends on the older of those two versions, without a version.

**What's checked.** The three answers. `tests/core.rs` checks that the text report draws its rule as the pull request has it, with and without subgroups, and that `vendor/` is untouched.

<!-- stage: stretch1 -->
Counting tells you how much you're taking on; now find out what it is. The pull request's description says nothing is sent to the network, and that's true, but a dependency can do a good deal without the network, and some of it happens before any of hourline's code runs. Look through `vendor/` for three things.

**Code that runs at build time.** A crate with a `build.rs` next to its `Cargo.toml` (or a `build = "..."` key in it) has a build script. Cargo compiles it and runs it before it compiles the crate, on the machine doing the build, with that user's permissions: yours, a contributor's, the CI runner's. It's meant for jobs such as generating code into the folder cargo gives it in `OUT_DIR` or finding a system library. It talks to cargo by printing lines that start `cargo:` (the Cargo Book now documents a `cargo::` form too, for Rust 1.77 and later; these crates use the older one), such as `cargo:rerun-if-changed=PATH` (run me again when this file changes), `cargo:rerun-if-env-changed=VAR` (run me again when this environment variable changes, because my output depends on it) and `cargo:rustc-env=VAR=VALUE` (set this variable for the crate's compilation, for `env!` to read). Nothing stops it doing anything else a program can do. A procedural macro is the same kind of thing: code that runs inside the compiler while your crate is compiled. The Cargo Book's page on build scripts lists every `cargo:` instruction. Read each build script you find, and ask whether what it does, and what it tells cargo it depends on, fits the job its crate is for.

Every `cargo build` and `cargo test` in this workspace has already run them both. That's the point: by the time you've built a dependency, its build script has had its turn. Neither of the two here reads anything outside its own crate, writes anywhere but cargo's `OUT_DIR` or uses the network, and neither names a variable that holds a password, key or token; the lesson is in what they print. (cargo itself keeps notes on each build script in `target/`, as the walkthrough shows.)

**A name that's nearly another name.** Publishing a crate under a misspelling of a popular one, and waiting for someone to type it, is a known trick, and it works because nobody reads crate names letter by letter. nashdown knows one of the crates here as a popular one.

**`unsafe`.** One crate uses `unsafe` and the rest don't. Find it, read the block and its `SAFETY` comment, and decide whether it was needed.

`find` and `grep` find the files to read. On the `kitchen` project:

```
$ find vendor -name build.rs
vendor/kettle/build.rs
$ grep -rn unsafe vendor
vendor/teapot/src/pour.rs:2:    unsafe { String::from_utf8_unchecked(bytes) }
```

Each answer is a crate's name alone, as `cargo tree` prints it, with no version, in a file next to `Cargo.toml`:

- `BUILD.txt`: the crate whose build script does more than its job needs.
- `MISSPELT.txt`: the crate whose name is a misspelling of another crate's.
- `UNSAFE.txt`: the crate that uses `unsafe`.

**What's checked.** The three answers. `tests/stretch1.rs` checks that each file holds the name of one of the pull request's crates, so a typing mistake shows there with a message rather than as a wrong answer, and that `vendor/` is untouched. Whether the `unsafe` block is sound is yours to judge; nothing checks it.

<!-- stage: stretch2 -->
nashdown wants rule 5 written down where CI can check it. [cargo-deny](https://embarkstudios.github.io/cargo-deny/) checks a crate graph against a policy in `deny.toml`. Write `deny.toml` at the root of the workspace, next to `Cargo.toml`, with three tables:

- `[licenses]`: an `allow` list of the six licences rule 5 accepts, by their SPDX identifiers (`"MIT"`, `"Apache-2.0"` and so on). cargo-deny refuses any licence that isn't allowed, and where a crate offers a choice (`MIT OR Apache-2.0`), one allowed choice is enough.
- `[bans]`: a `deny` list with the two crates from stretch 1 that rule 5 should keep out: the misspelt one and the one whose build script asks for more than it needs. Each entry is the crate's name in quotes, or a table with `crate` and a `reason`: `deny = [{ crate = "cosy", reason = "..." }]`.
- `[sources]`: crates.io only. `unknown-registry = "deny"` and `unknown-git = "deny"` turn a crate from any other registry or any git repository into an error; both are warnings by default. `allow-registry` lists the registries that are fine, and crates.io is the only one when you leave it out.

The cargo-deny book has a page for each table, and `cargo deny init` writes a `deny.toml` with every key in it and a comment on each, if you'd rather start from that (in a folder of its own: it won't overwrite one that's there).

Then run it at the root, `--offline` because there's nothing it needs to fetch:

```
cargo deny --offline check licenses bans sources
```

**If cargo-deny isn't installed, a green row for the two `with_cargo_deny` tests means nothing:** they pass as soon as `deny.toml` exists, without running anything, and only the text checks below look at your policy.

**It should fail.** The policy is for turning down a pull request like this one, so with the pull request's crates in the graph, a good `deny.toml` makes cargo-deny report an error for each problem. Here's its report for one of them on the `kitchen` project, whose `deny.toml` bans `cosy`:

```
error[banned]: crate 'cosy = 2.0.3' is explicitly banned
  ┌─ /home/sam/kitchen/deny.toml:5:10
  │
5 │ deny = ["cosy"]
  │          ━━━━ banned here
  │
  ├ cosy v2.0.3
    └── teapot v0.4.0
        └── kitchen v0.1.0
```

The others are `error[rejected]: failed to satisfy license requirements`, pointing at the crate's `license` line, and `error[source-not-allowed]: detected 'registry' source not explicitly allowed`. You'll see a `warning[duplicate]` for the crate that's there twice too, and a `warning[license-not-encountered]` for each allowed licence no crate uses; neither fails the run. It ends with a line such as `bans FAILED, licenses FAILED, sources FAILED`.

The easiest `deny.toml` to pass is one that allows everything. That isn't a policy, so the checks don't take it.

**What's checked.** `tests/stretch2.rs` reads `deny.toml` as text, with its comments left out: the `[bans]` table names both crates in quotes; the `[licenses]` table names all six licences in quotes, and the file names no GPL licence anywhere outside a comment; the `[sources]` table sets both keys to `"deny"`. Where cargo-deny is installed, two more tests run it with your `deny.toml`: on a copy of the pull request's graph, built from `vendor/`, it must report each of the four problems as an error, and on crates under each of rule 5's six licences, it must pass. Their names start `with_cargo_deny`. cargo-deny is one binary: `cargo install --locked cargo-deny@0.22.3` installs the version this app runs, and the stage doesn't need it.

<!-- stage: stretch3 -->
The review's conclusion: tabwright brings twelve packages, a build script that watches your home folder and your SSH agent, a misspelt crate, a GPL licence and a second registry, all to draw one line. hourline needs none of what it's for, and the rule itself is a few lines of code. Do without it.

Take `tabwright` out of `crates/hourline-report/Cargo.toml`, and write the text report's table in `crates/hourline-report/src/render/text.rs` with hourline's own code: labels on the left, padded to the widest of them and of `Total`; times on the right, lined up on their last character; two spaces between them; subgroups indented two spaces; then a rule of `─` (U+2500) as wide as the table, and the total. The output must be exactly what the pull request's is, the date line, the "No entries." case and the rounding note after the total included; the `text.rs` unit test and `tests/cli.rs` show it. hourline's names are ASCII, so a character is a column. `Formatter`'s width and alignment do the padding, as `{label:<width$}` and `{time:>width$}`, and `"─".repeat(n)` makes a rule.

If you take the line out of `Cargo.toml` before `text.rs` stops using tabwright, the build stops with:

```
error[E0432]: unresolved import `tabwright`
```

If you delete `.cargo/config.toml` while something still depends on fillchar, cargo can't even read the graph: `registry index was not found in any configuration: `wharf``. Once nothing uses tabwright, `.cargo/config.toml` has no job, and rule 5 would have you take it out; nothing checks that. Leave `vendor/` as it is: stretch 2's tests build their copy of the pull request's graph from it, and `[workspace] exclude` keeps it out of every build once nothing depends on it.

**What's checked.** `tests/stretch3.rs` runs `cargo tree` over the workspace and fails if it shows any package but hourline's own four; checks that `hourline-report`'s `Cargo.toml` no longer mentions tabwright; and renders reports with and without subgroups, with rounding and with nothing in them, against the pull request's output. The `deny` check runs cargo-deny with your `deny.toml` on the workspace, which must pass now; where cargo-deny isn't installed it shows as skipped. Then `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. What you'd write back to rpellow isn't checked; the walkthrough has a go at it.
