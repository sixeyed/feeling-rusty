<!-- stage: core -->
You don't need to hunt for what's undocumented: once nothing quietens the lint, clippy lists every item and its line. For each one, ask what a caller would get wrong if all they had was the signature.

---

The `#[allow(missing_docs)]` above `impl Plan` is what hides most of the list. `///` goes above an item; `//!` documents the thing it's inside, so at the top of `src/lib.rs` it documents the crate. rustdoc takes everything before the first blank `///` line as the summary, which is why the summary is one sentence on a line of its own.

---

Work down clippy's list from the top of `src/lib.rs`; on `Plan`, `new` and `save`, the summary goes above the old example. Spend the most on `scale`, the hardest: its detail is where the brief's rounding rules belong, and its example earns its place by asserting on an amount whose rounding a reader wouldn't guess.

<!-- stage: stretch1 -->
Read each failure and ask whether the example is wrong, or whether it shows something true that just isn't a normal successful run. Only one of the three needs its code changed.

---

Each attribute changes what counts as passing: `compile_fail` passes on a compile error, `should_panic` on a panic, and `no_run` once it compiles. The `?` error goes away when the example returns a `Result`, which a hidden last line, `Ok::<(), E>(())`, arranges.

---

The three places are the examples on `Plan`, `new` and `save`. The first two keep their code. `save`'s is the hardest: it has two kinds of error to pass on, so the type its hidden line names has to be one that each of them converts into.

<!-- stage: stretch2 -->
Switch the lints on before you write anything, and let clippy tell you which functions need which section.

---

`# Errors` and `# Panics` are Markdown headings inside the doc comment, like `# Examples`, each followed by a blank `///` line and sentences. An intra-doc link is a path in square brackets, `[`Plan::scale`]`, and in a method's docs `Self::` works as well.

---

Clippy's list names the functions that need a section, and each section's sentences come from that function's own body: what makes it return `Err`, or reach its `assert!`. A link belongs wherever your prose already names another item, so the brief's three links go where the docs explain how one item depends on another.

<!-- stage: stretch3 -->
Add the `include_str!` line first and run `cargo test --doc`: the README's blocks appear in the list as tests on the crate, and the failure tells you which block.

---

After a fence, a word such as `sh` or `text` says what language the block is in, and rustdoc compiles only blocks that are Rust or have no language at all.

---

The `include_str!` line goes at the very top of `src/lib.rs`. The rest is in `README.md`: the install block's opening fence, and the quick start's last line before `Ok(())`. That one is the harder: the value to check against is one you work out by hand from the brief's rounding rules.
