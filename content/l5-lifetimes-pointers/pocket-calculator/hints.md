<!-- stage: core -->
How much space does an `Expr` need, if an `Add` holds two whole `Expr`s, and each of those might be an `Add` too? What could an `Add` hold instead, whose size doesn't depend on how big the calculation behind it is?

---

A `Box<T>` is a pointer of a known size to a `T` on the heap, so it doesn't matter how big the `T` is, and it owns the `T`, so it's dropped along with the box. `Box::new` puts a value in a box. The compiler's help for both errors is the right one this time.

---

The type's fix is in the enum: the fields of the four operation variants change type, and `Number` doesn't change. Then each constructor's one line needs its two arguments put on the heap before they go in the variant. `eval` stays as it is.

<!-- stage: stretch1 -->
`undo` is given the whole calculation, so it owns everything inside it, boxes included. Does anything need copying to hand back the left side? `render` is only lent the calculation: what can it do with the boxes inside, and what can't it?

---

`*` on a box you own can move the value out of it, and the box's memory is freed. `*` on a reference can only read or borrow what it points at. Matching a reference against a pattern without the `*` binds each field as a reference.

---

In `undo`, the change is in the arm that matches the four operations: drop the copy, and take the left side out of the box you own; `Expr` still doesn't get `Clone`. In `render`, the change is on the `match` line, not in the arms, so that the arms bind references to the boxes.

<!-- stage: stretch2 -->
For each error, the compiler is saying it can't tell how many bytes a value takes. A `str` or an `[i64]` can be any length. How have you held text and slices until now, and which way of holding them owns what it points at?

---

`Box<str>` and `Box<[i64]>` are owned, live on the heap, and are two words each, a pointer and a length, whatever is inside. A `Vec` turns into a boxed slice with `into` or `into_boxed_slice`. Every type parameter has an unwritten `Sized` bound, and `?Sized` takes it off.

---

Four places change: the type of `Memory`'s `name` field, the return type of `tape` and its last line, and the bounds on `on_screen`'s `T`. `new`, `name` and `on_screen`'s parameter `value: &T` stay as they are.

<!-- stage: stretch3 -->
The tests use a `Checked` as if it were an `Expr`: they call `Expr`'s methods on it, lend it where an `&Expr` is wanted and put `*` in front of it, all from outside the module. What one thing about `Checked` would make all three work?

---

`std::ops::Deref` is the trait behind `*`. It has an associated type, `Target`, and one method, `deref`, which lends out a `&Target`. Once a type has it, the compiler calls `deref` for you: on `*`, when looking for a method, and when a `&Checked` is passed where a `&Expr` is wanted.

---

The fix is one new `impl` block in `stretch3.rs`, for `Deref`, with `Expr` as the target and a `deref` that lends out the calculation `Checked` keeps. `equals` and `has_working` don't change, and there's no `DerefMut`.
