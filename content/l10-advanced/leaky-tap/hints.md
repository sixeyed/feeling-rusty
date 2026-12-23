<!-- stage: core -->
The test passed because the check came after the read and threw the bad value away. What would it take for the read never to happen at all for hour 24, rather than happen and be ignored?

---

Safe Rust already has a read that checks the index first and gives you an `Option` for it: a slice's `get`, which hands back `Option<&u32>`. Nothing about this read needs a raw pointer.

---

The whole fix is in `Day::litres`: the `unsafe` block, the raw pointer and the `if` after it all go, and what's left is one bounds-checked lookup on `self.litres`, turned from an `Option<&u32>` into an `Option<u32>`. `night_flow` and `dripping` are fine as they are.

<!-- stage: stretch1 -->
There are two problems, one the tests show and one they can't. Where does the starter promise the compiler that the array is full of `T`s, and how much of it has been written at that moment? And on the early `return`, who drops the items already written?

---

The array shouldn't be a `[T; N]` until every slot holds a `T`. Until then it's a `MaybeUninit<[T; N]>` (or an array of `MaybeUninit<T>`), which never drops anything, so on the way out early the slots written so far have to be dropped by hand, with `ptr::drop_in_place` on the slice of them, and the rest left alone.

---

All of it is in `fill`. The array starts life as a `MaybeUninit` and only becomes a `[T; N]` on the last line, where you know every slot is written. The hard part is the `None` arm: it has to know how many slots are filled by then, so the loop has to keep count. `mem::forget` has no job left.

<!-- stage: stretch2 -->
The `# Safety` sections ask every caller to promise something the app, with a thread per meter, can never promise. The question isn't how to keep that promise, but how to get rid of the need for it.

---

A `static` without `mut` is only ever reached through a shared `&`, so it's safe to touch from anywhere, as long as its type does its own synchronisation behind that `&`. `AtomicU64` does it for a number, and `OnceLock` for a value that's made once. Neither needs `unsafe` to use.

---

In `src/usage.rs`, the two `static mut`s become plain `static`s of those two types, made with their `const` constructors, and the `unsafe` goes from all three functions, signatures, `# Safety` sections and blocks alike. The only design choice left is in `tariff`: which `OnceLock` method takes the loader, so that whichever thread asks first loads it.

<!-- stage: stretch3 -->
Read each of Miri's reports for the line, then for the test that was running. What do `nothing_above_the_level_is_none` and `swapping_a_reading_with_itself_changes_nothing` give these two methods that the other tests don't?

---

`sub` is only allowed to land inside the allocation or one past its end: moving one before the start is UB even if you never read there. And two `&mut` to the same reading can't both be alive at once, which is what `swap(1, 1)` makes. Slices have `swap`, and their iterators have `rposition`, a search from the back that gives a position.

---

In `last_above`, the pointer walk and its loop go, and what replaces them searches `self.litres` from the newest end for the first reading above the level. In `swap`, keep the `assert!`, since the test checks its message, and hand the swap itself to the vector instead of making two references by hand. Then `src/history.rs` has no `unsafe` left.
