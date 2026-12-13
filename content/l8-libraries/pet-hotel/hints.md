<!-- stage: core -->
Every lint attribute at the top of `lib.rs` says the same kind of thing: this lint, at this level, for the whole crate. Which of the attributes further down are really crate-wide rules too, and which one is a genuine exception for a single function?

---

The `[lints]` table has one sub-table per tool: `[lints.rust]` for rustc's lints, `[lints.clippy]` for clippy's with the `clippy::` taken off. Each entry is `lint_name = "level"`.

---

The tables go in `Cargo.toml` after `[dependencies]`, and which one a lint belongs in depends on whether its attribute had a `clippy::` prefix. Two attributes on two functions can become a single entry. When you're done, the only lint attribute left in `lib.rs` is the one on `temperature_alarm`.

<!-- stage: stretch1 -->
A group and a single lint inside it both set a level for that lint. Cargo needs to know which one wins, and the table's order doesn't tell it.

---

The long form of an entry is `{ level = "...", priority = n }`, and higher priorities override lower ones. `#[expect(lint, reason = "...")]` is the house's way to mark an exception.

---

In `[lints.clippy]`, only one of the two new entries needs the long form: the one that should lose when they disagree. In `lib.rs`, the three findings that should be fixed each have a help line showing how; the exception's attribute goes on `Guest`, and `temperature_alarm`'s attribute changes kind.

<!-- stage: stretch2 -->
Turn the three lints on first and let clippy list what they find. Then ask, for each finding, what the code was trying to do: debug, report to someone, or be sure of something it never checked.

---

`dbg!` returns the value you pass it, so the expression can stand without it. A `let ... else` binds a value from a pattern or leaves the function, all in one statement. An inner attribute, `#![...]`, at the top of a file applies to the whole file.

---

In `check_in`, the empty-name test and the first letter can become one step, and `gen` can take the letter rather than the name. `nightly_rate` and the `println!` need only deletions, plus whatever clippy points out after them. The example's prints keep their place, under one `expect` for the file.

<!-- stage: stretch3 -->
Change the edition first, and read the errors in the order they come: the compiler stops at the first kind of problem before it reports the next.

---

A raw identifier, `r#gen`, uses a keyword as a name. `unsafe extern "C" { ... }` is the 2024 form of the block. An `unsafe { ... }` block around a call is how a caller takes responsibility for an unsafe function's rules.

---

There are three places: the function `gen` and its one call, the `extern` block at the top of `lib.rs`, and the first line of `main` in `examples/front_desk.rs`. The `extern` block needs the same kind of exception `temperature_alarm` has; the example needs one too if you keep its line.
