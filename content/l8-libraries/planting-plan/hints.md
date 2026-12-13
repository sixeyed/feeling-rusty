<!-- stage: core -->
You don't need to hunt for what's undocumented: once nothing quietens the lint, clippy lists every item and its line. For each one, ask what a caller would get wrong if all they had was the signature.

---

The `#[allow(missing_docs)]` above `impl Plan` is what hides most of the list. `///` goes above an item; `//!` documents the thing it's inside, so at the top of `src/lib.rs` it documents the crate. rustdoc takes everything before the first blank `///` line as the summary, which is why the summary is one sentence on a line of its own.

---

Work down clippy's list from the top of `src/lib.rs`. Variants and fields get a single sentence each. On `Plan`, `new` and `save`, the summary goes above the old example, with a blank `///` line between them. The detail is worth most on `scale`: the brief's rounding rules belong there, and its example makes a small plan, scales it, and asserts on one amount whose rounding a reader might not guess.

<!-- stage: stretch1 -->
Read each failure and ask whether the example is wrong, or whether it shows something true that just isn't a normal successful run. Only one of the three needs its code changed.

---

Each attribute changes what counts as passing: `compile_fail` passes on a compile error, `should_panic` on a panic, and `no_run` once it compiles. The `?` error goes away when the example returns a `Result`, which a hidden last line, `Ok::<(), E>(())`, arranges.

---

On `Plan` and on `new`, the fix is a word after the opening fence, plus a sentence above the example saying what it shows. `save`'s example needs three changes: `?` in place of `unwrap`, a word after its fence, and a hidden last line whose error type can take both a `ParseError` and an `io::Error`.

<!-- stage: stretch2 -->
Switch the lints on before you write anything, and let clippy tell you which functions need which section.

---

`# Errors` and `# Panics` are Markdown headings inside the doc comment, like `# Examples`, each followed by a blank `///` line and sentences. An intra-doc link is a path in square brackets, `[`Plan::scale`]`, and in a method's docs `Self::` works as well.

---

Clippy will point at `parse` and `save` for errors and at `new` and `scale` for panics; each section says *when*, and the `assert!` in each panicking function tells you the condition. Put the `should_panic` example under `new`'s `# Panics` heading. In `parse`'s `# Errors` section, name each variant as a link. `Unit`'s link fits in a detail paragraph saying how each unit rounds, and `save`'s in its summary or detail, where it says what can read the file back.

<!-- stage: stretch3 -->
Add the `include_str!` line first and run `cargo test --doc`: the README's blocks appear in the list as tests on the crate, and the failure tells you which block.

---

After a fence, a word such as `sh` or `text` says what language the block is in, and rustdoc compiles only blocks that are Rust or have no language at all. `Plan` implements `Display`, which writes the plan as text, so `to_string()` gives a whole plan to compare.

---

The `include_str!` line goes at the very top of `src/lib.rs`, and any `//!` lines you keep come after it. In the README, the install block's opening fence gets a language. In the quick start, the `println!` becomes an `assert_eq!` on the scaled plan's text, worked out by the rounding rules for five square metres instead of two.
