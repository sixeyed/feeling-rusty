<!-- stage: core -->
Read each error the field causes for where it is, not only what it says. Code that writes out a whole `Filter`, every field by name, can't know about a field that didn't exist when it was written. What could hourline add that no existing code has to name?

---

The Cargo Book's semver chapter has a section for exactly this, "Major: adding a public field when no private field exists", and the one before it says a private field breaks such code just as surely. Its other side is "Minor: adding new public items": a new method breaks nobody, because nobody calls it yet. `without_tag` is already a new item, so its body only has to avoid giving `Filter` anything new.

---

In `sheet.rs`, `without_tag` can choose its entries itself, as `filter` and `select` beside it do, with `Entry::has_tag` deciding and the `#` taken off `name` first, the way `Filter::tag` takes it off. Nothing in `filter.rs` or `hourline-cli` needs to change.

<!-- stage: stretch1 -->
You can't stop anyone building a `Filter` with a literal without breaking the code that already does. What about a type nobody has built yet?

---

A struct whose fields aren't all `pub` can't be built with a literal outside its crate, so adding a field to it later is "Minor: adding or removing private fields when at least one already exists". `#[non_exhaustive]` does the same for a struct with `pub` fields, and the chapter's advice is to add it "when first introducing" a type. Either way, callers get a `Default`, a `new` and builder methods that take `self` and return it.

---

In `filter.rs`, give `Selection` private fields for its conditions. A `Filter` can be one of them, so `within`, `project`, `tag`, `matches` and `From<Filter>` can lean on `Filter`'s own methods; the tags to leave out need a field that can hold more than one. Then the `Select` impl, and the name in `lib.rs`'s `pub use`.

<!-- stage: stretch2 -->
A rename done kindly is two things at once: a new name for callers to move to, and the old name left working for the ones who haven't moved yet. Which of the two holds the code?

---

The `#[deprecated]` attribute, with its `since` and `note`, is in the Reference's diagnostics attributes. Using a deprecated item is the `deprecated` lint, a warning, which `-D warnings` makes an error, in our crates but not in the callers, which aren't workspace members.

---

In `sheet.rs`, the body moves to `date_range`, and `dates` becomes a forwarder under the attribute. Then let `cargo clippy --all-targets -- -D warnings` find the call in our own crates (it's in `hourline-report`), let `cargo test --workspace` find the ones in `sheet.rs`'s tests, and add the changelog's `### Deprecated` section.

<!-- stage: stretch3 -->
For each proposal, ask who has to write, implement or match the thing it changes: only hourline, or anyone using the library? Then ask whether code that worked against 0.4.0 has a way to stop compiling.

---

The chapter files each kind of change under a heading that starts with its verdict: there are sections on trait items, on enum variants, on making a function generic, and on Cargo features. Read the body as well as the heading; some of them come with a caveat about code that is rare, and say how they weigh it.

---

Apply each proposal in `hourline-core` as it's written, bring hourline's own code along where it says so, and run `cargo test --test core`. Look at the path of each error, `callers/` or `crates/`, and then find the chapter's section for that kind of change. For any that builds here, check that the section agrees, and why it would say so for callers you can't see.
