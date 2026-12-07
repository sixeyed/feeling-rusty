<!-- stage: core -->
You don't have to hunt for the places to change. Add the variant first, build, and the compiler lists every `match` that needs to know about it. The tests only reach the new rule through the filter, so all three places matter.

---

Each E0004 asks for one more arm. `split_whitespace` gives the words of a `&str`, `starts_with` says how a word begins, and `filter` and `count` turn the words into a number. In a `match self` arm, the limit is bound as a `&usize`, so it needs a `*` to compare with a `usize`.

---

The variant goes in the enum in `rules.rs`, with a doc comment like its neighbours. Its arm in `flags` compares a count of the body's links with the limit, and the counting belongs in a small private function beside `contains_ignoring_case`; its arm in `describe` formats the brief's reason. In `filter.rs`, the arm in `add` decides which end of the list the rule goes to, the same way as for a keyword rule.

<!-- stage: stretch1 -->
There are three jobs, in three files: a trait that says what every rule can do, a second type that implements it, and a filter whose list can hold both. `BuiltIn` already has the trait's two methods; they just aren't a trait yet.

---

Methods move from an `impl BuiltIn` block into an `impl Rule for BuiltIn` block with their bodies unchanged; trait methods have no `pub`. A `Vec` holds items of one size, so the list holds `Box<dyn Rule>`s, and `Box::new` makes a box from any rule. A `Box<BuiltIn>` becomes a `Box<dyn Rule>` wherever one is expected, with nothing more to write.

---

In `rules.rs`, the trait goes above the enum, and `BodyPhrase` goes below `BuiltIn`'s impl: a struct with a `String` field it owns, a `new` that copies the phrase into it, and an `impl Rule` that can reuse `contains_ignoring_case`. In `filter.rs`, the field's type changes, both branches of `add` box the rule before it goes in, and `add_rule` puts its box at the back. Last, the `pub use` line in `lib.rs` gets the two new names.

<!-- stage: stretch2 -->
Read one E0038 to the end: it names the method and the reason. The question isn't how to make `count_flagged` fit in the table, but how to keep it out of the table while every concrete rule still has it.

---

A `where` clause can go on one method, and in a trait, `Self` is whichever type is implementing it. `Sized` is the trait every type with a size known at compile time has, and `dyn Rule` doesn't have. A method whose `where` clause asks for `Self: Sized` is left out of the trait object's table, and can't be called through a `dyn Rule`.

---

In `rules.rs`, the bound goes on `count_flagged` alone, between its return type and its body; the rest of the trait is unchanged. `tally` goes in `filter.rs`, next to `reasons`, and is built the same way: one pair for each rule in the list, its description and a count of the messages its `flags` says yes to.

<!-- stage: stretch3 -->
There are two pieces: a way into the filter for a closure, and a function that picks a closure. The filter's list holds `Box<dyn Rule>`, and a closure has no `describe`, so something has to stand between the two.

---

A struct with two fields, the description and the `Box<dyn Fn(&Message) -> bool>`, can implement `Rule`. A closure kept in a field is called as `(self.field)(argument)`. `move` before a closure's bars makes it own what it captures, which a `'static` box needs. `to_lowercase` gives an owned `String`.

---

The wrapper struct and its `impl Rule` go in `rules.rs`, beside `BodyPhrase`, and `add_fn` in `filter.rs` builds one from its arguments and passes it to `add_rule`, boxed. `sender_rule` in `rules.rs` is one `if` on how the pattern starts, with a boxed `move` closure in each branch; each closure owns its own copy of the pattern, not the `&str` the function was given.
