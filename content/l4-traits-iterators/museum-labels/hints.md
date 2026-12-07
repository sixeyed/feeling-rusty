<!-- stage: core -->
Start with the errors that say `T` doesn't exist: where does a function declare its type parameters, and where would an `impl` block declare its own? Then, for the other two, ask what `labels` and `fmt` need to do with each item, and which blocks should promise it. Not every block needs the promise.

---

`impl<T>` declares `T` for the whole block. `impl<T: fmt::Display>` declares it with a bound, so the block only applies to a `Case<T>` whose `T` is `Display`. That works the same for a block of plain methods and for a trait impl like `Display for Case<T>`. Calling a method from such a block on a `Case<Coin>` needs `Coin` to be `Display`, which is what the errors in the tests are saying.

---

Put `<T>` straight after the `impl` of the block with `new`, `add` and `count`, with no bound. Add `: fmt::Display` to the `T` after `impl` in the block with `labels`, and in the `Display for Case<T>` block. Then, at the comment under `Coin`, write an `impl fmt::Display for Coin` with the same shape as `Exhibit`'s, writing the pence, `p coin` and the year in brackets.

<!-- stage: stretch1 -->
The default `label` runs for every type that implements `Label`, including ones that don't exist yet. What does it need `self` to be able to do, and what does the trait promise about `Self` so far?

---

A supertrait, `trait Label: Display`, makes `Display` a requirement for implementing `Label`, and lets the trait's default methods, and any code with a `T: Label` bound, use `Display` on the value. The compiler's help offers `ToString`, but the generic impl for `Case<T>` needs `Display` itself.

---

Change only the trait's header line so `fmt::Display` comes after a colon; leave `label`'s body as it is. Then, at the comment below `impl Specimen`, write an `impl fmt::Display for Specimen` that writes the name, `, found at ` and the place. Leave the three `impl Label` blocks as they are.

<!-- stage: stretch2 -->
The compiler isn't objecting to the body of the impl, only to its first line: whose trait it names, and whose type. Neither is yours. Which of the two could you make yours?

---

The orphan rule wants the trait or a type in the `impl` line to be defined in your crate, and a type wrapped in `Vec` doesn't count. A newtype, a tuple struct with one field like Kitchen scales' `Grams`, is a type of your own round a foreign one, so `Display` can go on it. Going the other way, your own trait can go on a foreign type.

---

Above the impl, declare `pub struct Gallery` as a tuple struct with one public `Vec<Exhibit>` field, and change the type after `for` to `Gallery`. In the body, change the first line so `exhibits` is a reference to field `.0` rather than `self`. At the comment at the bottom of the file, write an `impl Label` for `String` with an empty block.

<!-- stage: stretch3 -->
The blanket impl gives `Label` to every type that is `Display`. Which types already had an `impl Label`, written by hand, and are they `Display`?

---

A type can have at most one impl of a trait. When a blanket impl and a hand-written one both cover a type, the compiler won't pick one, even if they're identical: choosing the more specific impl is called specialisation, and it isn't available in stable Rust. The blanket impl already gives each of those types the same default `label`.

---

Leave `stretch3.rs` as it is. Delete the empty `impl Label` blocks for `Exhibit` and `Specimen` and the generic one for `Case<T>` from `stretch1.rs`, and the one for `String` from `stretch2.rs`, building after each to see the next conflict. Then take out the imports the warnings name.
