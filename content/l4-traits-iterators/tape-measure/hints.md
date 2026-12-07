<!-- stage: core -->
Work out 1 ft 8 in plus 6 in on paper. What do you do when the inches column reaches 12 or more, and which of the starter's impls ever do that?

---

The operators are ordinary methods: `add`, `sub`, `mul` and `add_assign`, one per `impl` block. Carrying is easiest if you stop thinking in two columns: `total_inches` turns any length into one number, and `from_inches` turns a number of inches back into feet and fewer than 12 inches. Both already work.

---

In each of `add`, `sub` and `mul`, replace the struct literal with a call to `Length::from_inches` on a sum, difference or product of whole inches, using `total_inches` on each `Length` side. In `add_assign`, don't repeat the arithmetic: assign to `*self` the result of the `+` you just fixed, with `*self` on its left.

<!-- stage: stretch1 -->
Ask the joiner whether 1 ft 12 in and 2 ft 0 in are the same piece of wood. Now ask the starter's `eq`. What is it comparing that the joiner isn't?

---

`PartialEq::eq` can compare anything you like, as long as the answer is what "equal" means for your type. For a length, that's how long it is, and the core stage left you a method that says exactly that in one number.

---

In `impl PartialEq for Length`, replace the body of `eq` with one comparison of the two lengths in whole inches, `self`'s and `other`'s. `impl Eq for Length {}` stays as it is, and nothing else in the file changes.

<!-- stage: stretch2 -->
Put 2 ft 0 in and 1 ft 12 in through `hash_of` in your head. The starter feeds the hasher the feet and then the inches. Are those the same two numbers for both lengths?

---

The rule is that `a == b` means `hash(a) == hash(b)`. The safe way to keep it is to hash exactly what `eq` compares, nothing more. `u32` implements `Hash`, so a `u32` value can feed itself into the hasher with `.hash(state)`.

---

In `impl Hash for Length`, replace the two lines in `hash` with one that feeds `state` the length in whole inches, the same number your `eq` compares. Don't hash a constant: it keeps the rule but fails the test that different lengths hash differently, and it makes every lookup check every item.

<!-- stage: stretch3 -->
The constants come first, because the tests don't compile without them. Then sort 1 ft 14 in and 2 ft 0 in by hand, and compare that with what the starter's `cmp` does when the feet differ. And when you've fixed `cmp`, does `partial_cmp` even call it?

---

Associated constants go inside `impl Length`, as `pub const NAME: Type = value;`, and inside the block they're `Self::NAME`. For the order, `u32::cmp` returns an `Ordering` already, so comparing two lengths can be one comparison of two `u32`s. `partial_cmp` should never work the answer out for itself on an `Ord` type: it should ask `cmp`.

---

Add the two `pub const` lines at the top of `impl Length`, writing `ZERO` with both fields set to zero, and swap the three `12`s and the zero literal in `total` for them. In `cmp`, replace the `if` with one `cmp` call on the two lengths' whole inches. In `partial_cmp`, replace the tuple comparison so it hands back whatever your `cmp` says, in the shape its return type asks for.
