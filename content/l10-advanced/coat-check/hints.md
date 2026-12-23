<!-- stage: core -->
Every method gets at the same `Option<T>`, and the only way to it is through `self.coat`. Ask what each method needs: to look at the option, to change it, or to give the whole box back. And ask what frees the box if nobody does.

---

Dereferencing a raw pointer: `*self.coat` is the `Option<T>` itself, `&mut *self.coat` a mutable reference to it, and `(*self.coat).method()` calls one of `Option`'s methods on it, such as `as_ref` or `take`. The box goes back with `Box::from_raw`, in an `impl<T> Drop for Peg<T>`.

---

Each of `hang`, `coat` and `take` is one `unsafe` block around a dereference, plus whatever safe code you want either side of it; for `hang`, get a `&mut Option<T>` first and decide on the safe side. The `// SAFETY:` comment on each says where the pointer came from, why it's still alive, and why the `&self` or `&mut self` you have means nothing else is using it. `drop` is the one place the pointer becomes a box again.

<!-- stage: stretch1 -->
A peg's place in the ring isn't `front + n` once the queue has gone past the last peg. Work out which peg is `n` places behind the hatch first, as a plain number, and only then make a pointer to it.

---

`(front + n) % capacity` keeps the index in the ring. `add`, `read` and `write` on `*mut Option<T>`; `Box::into_raw` and `.cast()` in `new`; `ptr::slice_from_raw_parts_mut` and `Box::from_raw` in `drop`.

---

A small private method that turns a place in the queue into a pointer to its peg saves writing the arithmetic, and its `unsafe` block, three times. In `hand_back`, the brief's jar example is the pattern, then the queue moves on; in `hang`, check for room before anything is written, and think about what `write` would do to a peg that had a coat on it. `drop` drops every peg at once, which is why the empty ones must hold `None`.

<!-- stage: stretch2 -->
Each unchecked method is its checked twin with the check taken out and the condition moved into the docs, where the caller can read it. The safe methods then become the check plus a call.

---

`unsafe fn` with a `# Safety` section in its `///` docs, `Option::unwrap_unchecked`, and an `unsafe` block, with its own `// SAFETY:` comment, for each unsafe operation inside the `unsafe fn` as well as for each call to one.

---

In `get_unchecked`, there are two unsafe steps, reaching the peg and assuming it holds a coat, and each `// SAFETY:` comment says which promise makes it fine: the caller's, or what you know about the pegs in the queue. `hang_unchecked` is the body of your old `hang` after its check. In `get` and `hang`, the comment on the call points at the check just above it.

<!-- stage: stretch3 -->
Write the invariants first, then read each front-desk method against them, asking of each: if the invariant held when it started, does it still hold when it ends, whatever state the carousel was in?

---

The method to suspect is one that changes a field without moving any coats. The invariant ties `front` and `len` to which pegs hold `Some`, so changing either without changing the pegs breaks it, except in the one case where every peg holds a coat.

---

`pass_over`'s comment says what the carousel does physically, but the queue isn't the rail: try it on a carousel that's only partly full and see which pegs are then in the queue. The fix needs no `unsafe` of its own, because you already have two safe methods that each keep the invariant.
