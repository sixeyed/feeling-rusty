<!-- stage: core -->
Start with the errors that say `T` doesn't exist: where does a function declare its type parameters, and where would an `impl` block declare its own? Then, for the other two, ask what `labels` and `fmt` need to do with each item, and which blocks should promise it. Not every block needs the promise.

---

`impl<T>` declares `T` for the whole block. `impl<T: fmt::Display>` declares it with a bound, so the block only applies to a `Case<T>` whose `T` is `Display`. That works the same for a block of plain methods and for a trait impl like `Display for Case<T>`. Calling a method from such a block on a `Case<Coin>` needs `Coin` to be `Display`, which is what the errors in the tests are saying.

---

The block with `new`, `add` and `count` needs its type parameter declared, with no bound. The other two `Case` blocks need theirs declared with a bound naming the trait that `to_string` and `{item}` rely on. For `Coin`, the place is the comment under it, and the model is `Exhibit`'s `Display` impl just above, with the format from the brief.

<!-- stage: stretch1 -->
The default `label` runs for every type that implements `Label`, including ones that don't exist yet. What does it need `self` to be able to do, and what does the trait promise about `Self` so far?

---

A supertrait makes another trait a requirement for implementing this one, and in return lets the trait's default methods, and any code with a `T: Label` bound, use that other trait on the value. The compiler's help offers `ToString`, but the generic impl for `Case<T>` needs `Display` itself.

---

The fix is in the trait's header line, not in `label`'s body: what could the header say about every type that implements `Label`? Once it does, the note on the next error names the trait `Specimen` is missing. Write that impl at the comment below `impl Specimen`, with the format from the brief, and leave the three `impl Label` blocks alone.

<!-- stage: stretch2 -->
The compiler isn't objecting to the body of the impl, only to its first line: whose trait it names, and whose type. Neither is yours. Which of the two could you make yours?

---

The orphan rule wants the trait, or the type the impl is for, to be defined in your crate, and a type wrapped in `Vec` doesn't count. A newtype, a tuple struct with one field like Kitchen scales' `Grams`, is a type of your own round a foreign one, so a foreign trait can go on it. Going the other way, your own trait can go on a foreign type, and a trait whose only method has a default needs nothing in its block.

---

Declare the newtype just above the guide's impl and make the impl's `for` type the newtype. In the body, only the line that sets `exhibits` changes: it has to reach the list through the newtype's field instead of being `self`. For the signs, the place is the comment at the bottom of the file: an impl of the museum's trait for the standard library's owned text type.

<!-- stage: stretch3 -->
The tests' `Fossil` can't have an `impl Label` written for it by name: it lives in the test file. What impl could cover it without naming it? Then, once you've written it, ask which types now have two impls of `Label`.

---

A blanket impl is generic over the type itself: one impl for every `T` that meets a bound. Its shape is the generic `Display for Case<T>` impl from core, with the bare type parameter where the `Case<T>` was. A type can have at most one impl of a trait, and stable Rust has no specialisation, so it can't prefer the more specific of two overlapping impls.

---

Write the blanket impl at the comment at the bottom of `stretch3.rs`, bounded on the trait every label is built from. Each E0119 then names a pair of impls for one type: yours, and one written earlier. Decide which of the two can stay, given that the tests' `Fossil` needs yours, and why the compiler can't choose for you. `Notice`'s pair is the same decision, even though its impl has a body. Then remove the imports the warnings name.
