<!-- stage: core -->
Two different times are at work here: the macro runs while the user's code compiles, and the code it writes runs later. The title belongs to the first: by the time a test runs, it should already be a plain string in the impl.

---

`input.ident` is the name, and `to_string()` turns it into a `String` you can walk with `chars()`. `char::is_uppercase` spots the start of a word and `char::to_uppercase` gives the capital, as an iterator a `String` can `extend` with. A `String` dropped into `quote!` with `#` becomes a string literal.

---

All of it is in `derive_badge`, in `badge-derive/src/expand.rs`: build the title as an ordinary `String` before the `quote!`, then put it in the impl twice, once as the constant and once for `badge` to give back. The impl the starter writes is the shape to keep.

<!-- stage: stretch1 -->
The badge's lines depend on the struct, so the macro has to look inside it and write one piece of code per field. Work out in the macro what each line needs, and let the generated code do only the formatting.

---

Match `input.data` down to `Data::Struct` and its `Fields::Named`, and collect each field's `ident`. `quote!`'s `#( ... ),*` writes one copy per item of a `Vec`, and `Generics::split_for_impl` gives the three pieces a generic impl needs.

---

In `derive_badge`, gather two lists before the `quote!`: each field's name as a string, for the label, and its `Ident`, to read with `self.`. Inside, the badge is an array that starts with the title and goes on with one formatted line per field. Unit structs have an empty list, not a special case. The generics go in the `impl` line.

<!-- stage: stretch2 -->
There are two changes, in two files: one so the compiler lets `#[badge(...)]` through at all, and one so the macro reads it. Reading it means deciding, for each field, whether it's on the badge and what it's called.

---

`attributes(badge)` in `#[proc_macro_derive(...)]` declares the helper. A field's `attrs` holds its attributes, `Attribute::path().is_ident` picks yours, and `Attribute::parse_nested_meta` hands you each option; `meta.value()?.parse::<syn::LitStr>()` reads a `label`.

---

In `expand.rs`, give each field a small set of options (skip or not, and a label if there is one) read by a helper function returning `syn::Result`, so the `?`s inside it work; `derive_badge` then leaves out the skipped fields while it gathers its two lists, and uses a label in place of the name where there is one.

<!-- stage: stretch3 -->
Every mistake has a moment when the macro first knows about it: the kind of type as soon as it looks at `data`, an unknown option while it parses an attribute. That's where the error starts, and from there it only needs to travel back out.

---

`syn::Error::new(span, message)` or `new_spanned(&tokens, message)` makes the error, `DataEnum` has an `enum_token` and `DataUnion` a `union_token`, each with a `span`, and `ParseNestedMeta::error` makes one at the option you're parsing. `return Err(...)` and `?` carry it to `lib.rs`.

---

The kinds of type that can't have a badge are the arms of the match on `input.data` and its `fields` that aren't named fields: each returns its own error there. The unknown option is the last branch of your `parse_nested_meta` closure, with the option's name in the message. The doc test goes on the `Badge` trait in the root's `src/lib.rs`.
