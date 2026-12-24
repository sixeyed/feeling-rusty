<!-- stage: core -->
The diff shows one new line in `hourline-report`'s `Cargo.toml`. The graph shows what that line costs:

```
$ cargo tree --prefix none | sort -u
```

Counting each different line once (a trailing `(*)` only means that package's dependencies were already shown; `glyphspan` 0.3.1 appears twice without one) and leaving out hourline's four packages, twelve are left: `tabwright`, `boxrule`, `glyhpspan`, `cellpad`, `fillchar`, `glyphspan` 0.3.1, `numalign`, `termhue`, `hueprobe`, `wrapline`, `glyphspan` 0.2.4 and `softhyphen`. One direct dependency, eleven that came with it. Cargo said so itself on the first build, `Locking 12 packages to highest compatible versions`, though only once, when it wrote `Cargo.lock`.

`cargo tree -d` lists `glyphspan` twice, 0.2.4 and 0.3.1. Cargo treats versions that semver says are incompatible (for a `0.y` crate, a different `y`) as different crates, builds both and links both, so the duplicate costs build time and binary size, and two copies of a type that don't interoperate. Inverting the tree on the older one shows why it's there:

```
$ cargo tree -i glyphspan@0.2.4
glyphspan v0.2.4 (.../vendor/glyphspan-0.2.4)
└── wrapline v0.9.3 (.../vendor/wrapline)
    └── tabwright v0.6.2 (.../vendor/tabwright)
        └── hourline-report v0.4.0 (.../crates/hourline-report)
```

`wrapline` still asks for `glyphspan = "0.2"`. That's a fact about wrapline, not about hourline, and nothing hourline could change short of patching someone else's crate. It's also a sign of how far the tree is from hourline's control: hourline uses tabwright to pad two columns, and wrapline, which wraps long cells, comes along whether hourline wraps anything or not. Every crate tabwright depends on is unconditional, with no feature to leave it out.

This is the first question of any dependency review: not "is this crate good?" but "what else am I agreeing to?". Each of those twelve has its own authors, its own releases and its own `Cargo.toml`, and from now on every one of them changes under hourline's feet whenever someone runs `cargo update`.

The answers: `ADDED.txt` is `12`, `TWICE.txt` is `glyphspan`, `SECOND.txt` is `wrapline`.

<!-- stage: stretch1 -->
Two crates have build scripts. `glyphspan`'s reads its own `data/wide.txt` and writes a Rust table into `OUT_DIR` for `src/lib.rs` to include, the job the Cargo Book describes: "Build scripts may save any output files or intermediate artifacts in the directory specified in the `OUT_DIR` environment variable. Scripts should not modify any files outside of that directory."

`hueprobe`'s is the other kind:

```rust
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=TERM");
    println!("cargo:rerun-if-env-changed=COLORTERM");
    println!("cargo:rerun-if-env-changed=HOME");
    println!("cargo:rerun-if-env-changed=SSH_AUTH_SOCK");
    println!("cargo:rerun-if-env-changed=CARGO_HOME");
    println!("cargo:rustc-env=HUEPROBE_PROFILE=truecolor");
}
```

It prints seven lines and reads nothing. But `rerun-if-env-changed` "tells Cargo to re-run the build script if the value of an environment variable of the given name has changed", which a script only needs when its output depends on that variable. A colour probe has a reason to care about `TERM`; none to care about your home folder, your SSH agent's socket or cargo's own folder, where your registry credentials live. Asking about them is the shape of a script that reads them. Even the stated job is wrong: the terminal at build time is the builder's, not the user's. So `BUILD.txt` is `hueprobe`.

The directive alone moves data, too. cargo records the value of every variable named in `rerun-if-env-changed`, so that it can tell when one changes, in the script's fingerprint under `target/debug/build/hueprobe/<hash>/fingerprint/`:

```
{"RerunIfEnvChanged":{"var":"TERM","val":"xterm-256color"}}
```

and the same for `HOME`, `SSH_AUTH_SOCK` and `CARGO_HOME`. Watch a token, and every build writes it to disk in plain text: the list of watched variables is part of the review.

`MISSPELT.txt` is `glyhpspan`, two letters swapped from `glyphspan`, by a different author, under `boxrule`. Its code is a copy of glyphspan's, so nothing breaks to give it away.

`UNSAFE.txt` is `numalign`. Its `from_utf8_unchecked` is sound, as the `SAFETY` comment argues, but saves one UTF-8 check on a few bytes; `String::from_utf8` or `push_str` does the job with nothing to argue about.

Tools help; none is installed here, and these descriptions come from their documentation. cargo-geiger "lists statistics related to the usage of unsafe Rust code in a Rust crate and all its dependencies"; cargo-vet checks that each dependency has been audited by someone you trust; cargo-audit and cargo-deny's `advisories` check use the RustSec Advisory Database, fetched over the network.

<!-- stage: stretch2 -->
Each part of rule 5 is one table:

```toml
[licenses]
# Permissive licences only. Anything not listed is refused.
allow = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib"]

[bans]
multiple-versions = "warn"
deny = [
    { crate = "glyhpspan", reason = "one letter away from glyphspan, by someone else: use glyphspan" },
    { crate = "hueprobe", reason = "its build script watches HOME, SSH_AUTH_SOCK and CARGO_HOME" },
]

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

Run on the pull request, cargo-deny 0.22.3 reports four errors:

```
error[source-not-allowed]: detected 'registry' source not explicitly allowed
3 │ fillchar 0.2.0 sparse+https://wharf.example.org/index/
error[rejected]: failed to satisfy license requirements
6 │ license = "GPL-3.0-only"
error[banned]: crate 'glyhpspan = 0.3.1' is explicitly banned
error[banned]: crate 'hueprobe = 0.1.2' is explicitly banned
bans FAILED, licenses FAILED, sources FAILED
```

(the first line of each report, cut down). The licence is the one nobody would have spotted by reading the pull request: `softhyphen` is two levels down, under `wrapline`, and its GPL-3.0-only would, on the usual reading, mean programs distributed with it being distributed under the GPL's terms. That isn't a legal opinion; rule 5 refusing copyleft is the reason to turn it down. The source is fillchar's registry, which `.cargo/config.toml` quietly swapped for a folder; the sources check reads where each package in `Cargo.lock` comes from, and path dependencies have no source to check.

Every way of passing by weakening the policy leaves something in: adding `GPL-3.0-only` to `allow`, or a `[[licenses.exceptions]]` entry for softhyphen; a ban in a comment or in `skip` (which only quiets the duplicate warning); `wharf` in `allow-registry`; a `[graph] exclude` that hides the crates from the check. Each one makes cargo-deny pass a pull request rule 5 refuses, which is why the tests run it on the pull request's crates.

`multiple-versions = "deny"` would be stricter than rule 5 asks; a warning is enough to start a conversation. cargo-deny's `[bans.build]` table can also refuse crates with build scripts outside an allow list, though its own documentation warns it "does **NOT** protect you from actively malicious code". In CI, the command is the one you ran, as a step of the lint job.

<!-- stage: stretch3 -->
The pull request needed two columns and a line. The table code tabwright replaced is about thirty lines, and the rule is one more:

```rust
let mut rows = Vec::new();
for group in &report.groups {
    rows.push((0, group.key.to_string(), group.total.to_string()));
    for subgroup in &group.subgroups {
        rows.push((INDENT, subgroup.key.to_string(), subgroup.total.to_string()));
    }
}
let total = report.total.to_string();
// Names are ASCII (letters, digits, `-` and `_`) and times are too, so a
// character is a column.
let label_width = rows
    .iter()
    .map(|(indent, label, _)| indent + label.chars().count())
    .chain(Some("Total".len()))
    .max()
    .unwrap_or_default();
let time_width = rows
    .iter()
    .map(|(_, _, time)| time.chars().count())
    .chain(Some(total.chars().count()))
    .max()
    .unwrap_or_default();

for (indent, label, time) in &rows {
    let width = label_width - indent;
    let _ = writeln!(out, "{:indent$}{label:<width$}  {time:>time_width$}", "");
}
let rule = "─".repeat(label_width + 2 + time_width);
let _ = writeln!(out, "{rule}\n{:<label_width$}  {total:>time_width$}", "Total");
```

Then the `tabwright` line goes from `hourline-report/Cargo.toml`, `cargo tree` shows four packages again, and the `deny` check passes on the workspace with the policy you wrote, warning only about the licences nobody uses yet. Delete `.cargo/config.toml` too; it has nothing left to do.

The trade is honest: tabwright measures display width, and this code counts characters, which is wrong for wide characters. hourline's names can't have any, so the code says so in a comment, and the day they can is the day to have that conversation on an issue, as rule 5 asks.

What to write back to rpellow is the other half of the review. Thank them, say the rule is right, and give the evidence: twelve packages, a GPL-3.0-only licence two levels down, a crate from another registry, a misspelt crate, and a build script that asks about secrets. Then offer the way forward, the thirty lines, so that #186 gets fixed either way. A refusal that comes with its reasons, and a route, is what keeps a contributor coming back.
