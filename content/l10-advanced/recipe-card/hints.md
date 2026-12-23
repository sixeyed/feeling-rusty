<!-- stage: core -->
There are two halves to write. The pattern says what a call looks like, comma and colon included; the code on the right is ordinary Rust that reads one field from a `&str`, the kind you've written plenty of times, with three holes where the call's pieces go.

---

The pattern needs three captures: the card as an `expr`, the name as an `ident` and the type as a `ty`, with the call's own `,` and `:` between them as plain tokens. In the code, `stringify!` turns the name into the text to compare, `str::split_once` splits a line at its first colon, and `str::parse::<T>()` with `.ok()` turns the value into an `Option`.

---

The whole arm replaces the stub's, and its code must be one expression: one chain, or a block of its own in `{{ }}`. Mention the card's capture once in it, at the front, so it's worked out once, and put the type's capture where `parse` is told what type to make.

<!-- stage: stretch1 -->
The pattern you need is one ingredient's pattern, said "any number of times, with commas between". The code is the same: one ingredient's code, written out once for each match, inside something that makes a `Vec`.

---

`$( ... ),*` repeats in both halves of an arm. Inside the pattern's repetition, one ingredient is an `ident`, the plain tokens `=>`, and an `expr`; `$(,)?` after the repetition allows a last comma. `vec![...]` with a repetition inside it builds the list.

---

`Ingredient` is a plain struct beside the macro, and the macro needs `#[macro_export]`. In the arm's code, put one `Ingredient { .. }` inside a repetition inside `vec![]`, using both captures, and the name's text comes from the same macro you used in the core.

<!-- stage: stretch2 -->
Split the job in two: the outer shape of the card (title, serves, then a list), and what one amount turns into. The list is the stretch 1 macro again with a different item; the amount is a choice between three spellings, and a choice between spellings is what arms are for.

---

Give the macro internal arms that start with a token such as `@amount`, one for each unit, plus one main arm for the whole card. The main arm captures the number as a `literal` and the unit, if there is one, inside `$( ... )?`, and calls `$crate::recipe!` with `@amount`, the number and the unit to choose the `Amount`. Every type and macro the code names starts with `$crate::`.

---

The internal arms go first; each writes one `Amount` variant and matches its unit as a plain word, or no word at all for `Whole`. In the main arm, the list of ingredients is a repetition in which each item begins with the comma before it, followed by an optional last comma, so that a card with no ingredients matches too. Then go back to `ingredients!` and check every path in its code.

<!-- stage: stretch3 -->
Do what the compiler does, one step at a time: pick the arm, put the call's tokens where the metavariables are, and write the result down before you work out a single number.

---

Three ideas, one per macro. An `expr` capture stays one expression when it's put back, as if it had brackets round it. A `tt` is a single token or a whole bracketed group. Hygiene keeps a macro's own `let` apart from a caller's variable of the same name.

---

For `half_batch!`, write out the expansion and mark where the capture begins and ends before you work anything out. For `count_steps!`, write each call the macro makes on its own line, until one matches the first arm. For `season!`, write out the expansion and label each `salt` in it with the line of code that wrote it, the macro's or the caller's, and look each one up from there.
