<!-- stage: core -->
Before this pull request, hourline's graph was its own four packages and nothing else. Everything else `cargo tree` shows now came with it. How would you make a list of them that's easy to count, and to look along for a name that appears twice?

---

`cargo tree --prefix none` puts one package on each line, and a package used in several places has several lines, some ending `(*)` and some not. What you're counting is distinct name-and-version pairs. `cargo tree -d` answers the second question on its own, and `cargo tree -i` with `name@version` answers the third.

---

All three answers come from `cargo tree` at the workspace root: the flat listing for `ADDED.txt`, where the work is in deciding which lines are the same package; `-d` for `TWICE.txt`; and an inverted tree on one particular version for `SECOND.txt`.

<!-- stage: stretch1 -->
Read rather than run. Which files in a crate are code that runs while you build, rather than code your program calls later? And which of these crates have a name you'd recognise, and which are suspiciously close to one?

---

Build scripts are `build.rs` files, and two crates here have one. For each, ask what the `cargo:` lines it prints tell cargo: `rerun-if-env-changed` names the environment variables the script's output depends on. For the names, put every crate's name side by side, as `cargo tree --prefix none` lists them, and read them a letter at a time; REVIEW.md says which one nashdown knows.

---

`find vendor -name build.rs` gives the scripts. Open each one, and of every file it reads and every variable it watches, ask whether the job its crate's `description` states needs it. For the names, compare each crate's name with the crates you've heard of, REVIEW.md's included. `grep -rn unsafe vendor` finds the third.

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
