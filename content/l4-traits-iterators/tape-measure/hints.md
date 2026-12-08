<!-- stage: core -->
Work out 1 ft 8 in plus 6 in on paper. What do you do when the inches column reaches 12 or more, and which of the starter's impls ever do that?

---

The operators are ordinary methods: `add`, `sub`, `mul` and `add_assign`, one per `impl` block. Carrying is easiest if you stop thinking in two columns: `total_inches` turns any length into one number, and `from_inches` turns a number of inches back into feet and fewer than 12 inches. Both already work.

---

The four bodies to change are `add`, `sub`, `mul` and `add_assign`. In the first three, drop the struct literal and take the one-column route from hint 2 instead of adding feet to feet and inches to inches. In `add_assign`, don't repeat the arithmetic at all: reuse the `+` you've just fixed.

<!-- stage: stretch1 -->
Ask the joiner whether 1 ft 12 in and 2 ft 0 in are the same piece of wood. Now ask the starter's `eq`. What is it comparing that the joiner isn't?

---

`PartialEq::eq` can compare anything you like, as long as the answer is what "equal" means for your type. For a length, that's how long it is, and the core stage left you a method that says exactly that in one number.

---

The only change is the body of `eq` in `impl PartialEq for Length`: one comparison, using the method from hint 2. `impl Eq for Length {}` stays as it is, and nothing else in the file changes.

<!-- stage: stretch2 -->
Put 2 ft 0 in and 1 ft 12 in through `hash_of` in your head. The starter feeds the hasher the feet and then the inches. Are those the same two numbers for both lengths?

---

The rule is that `a == b` means `hash(a) == hash(b)`. The safe way to keep it is to hash exactly what `eq` compares, nothing more. `u32` implements `Hash`, so a `u32` value can feed itself into the hasher with `.hash(state)`.

---

In `impl Hash for Length`, replace the two lines in `hash` with one that feeds `state` what your `eq` compares. Don't hash a constant: it keeps the rule but fails the test that different lengths hash differently, and it makes every lookup check every item.

<!-- stage: stretch3 -->
The constants come first, because the tests don't compile without them. Then sort 1 ft 14 in and 2 ft 0 in by hand, and compare that with what the starter's `cmp` does when the feet differ. And when you've fixed `cmp`, does `partial_cmp` even call it?

---

Associated constants go inside `impl Length`, as `pub const NAME: Type = value;`, and inside the block they're `Self::NAME`. For the order, `u32::cmp` returns an `Ordering` already, so comparing two lengths can be one comparison of two `u32`s. `partial_cmp` should never work the answer out for itself on an `Ord` type: it should ask `cmp`.

---

There are three places to edit. The constants go at the top of `impl Length`, and then they replace the `12`s and the zero length further down. The `cmp` body is where the order is decided, so make it agree with your `eq`. The `partial_cmp` body should do no comparing of its own: it defers to `cmp`.
