<!-- stage: core -->
Before this pull request, hourline's graph was its own four packages and nothing else. Everything else `cargo tree` shows now came with it. How would you make a list of them that's easy to count, and to look along for a name that appears twice?

---

`cargo tree --prefix none` puts one package on each line, but a package used in several places is printed more than once, the later times with `(*)`. What you're counting is distinct name-and-version pairs. `cargo tree -d` answers the second question on its own, and `cargo tree -i` with `name@version` answers the third.

---

Run `cargo tree --prefix none` at the root, leave out hourline's four and the repeats, and count what's left: that's `ADDED.txt`. `cargo tree -d` names `TWICE.txt`'s crate. Then invert the tree on the lower of its two versions; the line directly under the first one in that output is `SECOND.txt`.

<!-- stage: stretch1 -->
Read rather than run. Which files in a crate are code that runs while you build, rather than code your program calls later? And which of these crates have a name you'd recognise, and which are suspiciously close to one?

---

Build scripts are `build.rs` files, and two crates here have one. For each, ask what the `cargo:` lines it prints tell cargo: `rerun-if-env-changed` names the environment variables the script's output depends on. For the names, put every crate's name side by side, as `cargo tree --prefix none` lists them, and read them a letter at a time; REVIEW.md says which one nashdown knows.

---

`find vendor -name build.rs` gives the two scripts. One reads a data file of its own crate and writes into `OUT_DIR`, which is building. For the other, read its crate's `description` in `Cargo.toml` and ask what that job has to do with each variable the script watches. For the misspelling, compare the names in the `tabwright` and `boxrule` manifests' `[dependencies]`. `grep -rn unsafe vendor` finds the third.

<!-- stage: stretch2 -->
Rule 5 has three parts, and cargo-deny has a check for each: licences, bans and sources. Each one's table in `deny.toml` says what is allowed or what is refused. What does each part of rule 5 turn into?

---

`[licenses] allow` lists SPDX identifiers, and anything not listed is refused. `[bans] deny` lists crate names. `[sources]` has `unknown-registry` and `unknown-git`, which are warnings until you say otherwise. Run `cargo deny --offline check licenses bans sources` after each change and read which errors appear.

---

The place is `deny.toml` at the root, a table for each part of rule 5 as the brief lists them. Work one table at a time against cargo-deny's report on this workspace: in the end you want four errors, softhyphen's licence, one for each ban and fillchar's registry. If one of them goes away after a change, look for the exception, skip or allowed registry that let it through.

<!-- stage: stretch3 -->
The pull request uses a large crate for a small job: lining up two columns and drawing one line. What did `text.rs` need from tabwright, exactly? hourline's own code already pads times and labels in other places.

---

`format!`'s width and alignment, `{text:<width$}` and `{text:>width$}`, pad to a width you work out at run time. Since hourline's names and times are ASCII, `chars().count()` measures a cell, and a rule is `"─".repeat(width)`. The `text.rs` unit test shows the exact output.

---

In `render`, the part between the empty-report check and the rounding note is what tabwright did. The column widths have to be known before the first row is written, so that part looks at the groups twice. The `Cargo.toml` line goes last, once nothing in `text.rs` names tabwright.
