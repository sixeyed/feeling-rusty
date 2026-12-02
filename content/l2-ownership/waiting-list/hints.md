<!-- stage: core -->
For each error, find the line where the value moved and the line where it was used afterwards. The compiler points at both. Then ask: is the move wrong, or is it just happening at the wrong moment?

---

You can't move a `String` out of a `Vec` by indexing (E0507), because that would leave a hole in the list. `Vec::remove` takes the element out properly and hands it to you. A `for` loop over a `Vec` (not a reference to one) takes ownership of the whole `Vec`, so it is gone afterwards (E0382). And a variable that has been moved from isn't dead for ever: assign it a new value and you can use it again.

---

`call_next`: `queue.remove(0)` already returns the `String` you want, so the function body can be that one expression. `join_all`: read `party.len()` into a variable before the loop and return that. `into_groups`: straight after `groups.push(group);`, give `group` a fresh value with `group = Vec::new();`, so the next name has somewhere to go.

<!-- stage: stretch1 -->
Every error here names three places: where a borrow starts, where the list is changed, and where the borrow is used later. For each function, ask whether that reference has to be alive at the moment the list changes.

---

A `for` loop over `queue.iter()` borrows the whole list until the loop ends, so nothing in its body can change the list (E0502). A loop over index numbers borrows nothing between one step and the next. A reference into a `Vec` can't survive a `push`, but you can take the reference after the pushing is done. And when all you want from an entry is its `u32`, copy the number out: a number isn't a borrow.

---

`move_up`: loop with `for position in 0..queue.len()` and test `queue[position].1 > limit`; the length never changes, because each `remove` is followed by an `insert`. `admit`: move the line `let next = &queue[0];` down so it comes after the loop. `no_overtaking`: replace the reference with `let floor = queue[index].1;` and compare and assign with `floor`.

<!-- stage: stretch2 -->
In each function, look at what the second `&mut` is used for. Does the code change that entry through it, or only read it, or is it about to be thrown away?

---

Two `&mut` into one list at the same time is E0499, whatever the indexes are. Three ways round it: slices have a `swap(a, b)` method that exchanges two whole elements; `Vec::remove` gives you an element to own, with no borrow left behind; and a `u32` can be copied out so there is no reference to hold. A short borrow like `queue[i].1 = wait;` is over by the end of its statement, so any number of those in a row is fine.

---

`swap_places`: call `queue.swap(a, b)` to exchange the whole entries, then swap the two waits back with a temporary `u32`: `let wait = queue[a].1; queue[a].1 = queue[b].1; queue[b].1 = wait;`. `merge`: start with `let (name, wait) = queue.remove(gone);` and only then take `&mut queue[keep]`; `keep` hasn't shifted, because `gone` was behind it. `restagger`: keep a running `let mut wait = queue[0].1;` and in the loop do `wait += gap; queue[i].1 = wait;`.

<!-- stage: stretch3 -->
For each variable declared with a bare `let`, trace every route from the declaration to the place it is read. Is there a route, even one you know can't happen, where nothing is assigned? Is there a route where it is assigned twice?

---

E0381, "used binding is possibly-uninitialized", means some route reaches the use without an assignment. The compiler doesn't reason about your conditions: a `while` loop might run zero times, and an `else if` might be false even when you can see it never will be. E0384, "cannot assign twice to immutable variable", is the opposite problem. The tidy fix for a value chosen by a branch is to make the `if` an expression: `let x = if ... { a } else { b };`.

---

`slot_in`: the doc comment says where someone goes when nobody waits longer, so start with `let mut position = queue.len();`. `wait_band`: write `let band = if minutes < 15 { "short" } else if minutes < 45 { "medium" } else { "long" };` with a plain `else` as the last arm; that satisfies clippy's `needless_late_init` too. `longest_wait`: join the two lines into `let mut longest = 0;`.
