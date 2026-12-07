<!-- stage: core -->
Every answer in this stage is already in one of the inputs, so nothing here needs a new `String`: the work is finding the right piece and handing it back. For `find_first`, decide what "earliest" is measured by, and what an empty needle would do to that measure.

---

`str::matches` and `str::lines` hand out slices of the string they're called on. `str::find` gives the byte position of a match, and `&text[a..b]` cuts a slice there. `Iterator::min_by_key` keeps the first of several equal smallest items. `offset_of` uses `as_ptr()` and `as usize`, as Timetable's `lies_inside` did.

---

`find_all` and `first_line_with` are each one chain on `text`, with an early return in `find_all` for the empty needle. In `find_first`, the two halves of the answer come from different places: the needle is the list's own `&'n str`, copied out of the list rather than borrowed from it, and the match is a slice of `text`, cut where `find` said it starts. Compare candidates by position alone, and let the order of the list settle ties. `offset_of` is `lies_inside` with a subtraction once the check has passed.

<!-- stage: stretch1 -->
Begin with the struct on its own and let the compiler ask for what it needs. Then, for each method, ask two questions: when the caller drops the highlighter, should the returned value still be usable? And when they drop the needle?

---

The struct and its `impl` line follow Timetable's `Departure<'a>`, and inside the `impl`, `'a` is the needle's lifetime. By rule 3 a reference returned from a `&self` method with no lifetime written gets `self`'s. A method can declare a lifetime of its own, as Phrase book's `first_unknown` did.

---

In `needle`, the return type takes the lifetime the needle came in with, which the struct already has a name for, and the body copies the stored reference out. In `matches`, the text and the result share a lifetime that is neither `self`'s nor the struct's `'a`, so the method declares one; the body can hand the work to `find_all`.

<!-- stage: stretch2 -->
There are two outcomes, and it's cheapest to know which one you're in before building anything. Then think about how to walk through the text once, copying the unchanged stretches and adding markers around each match.

---

`Cow` is the one from Timetable's last stage, and its lifetime is the borrowed variant's, so it follows `text` as the result of `matches` did. For the owned text: `String::push_str` appends a slice, `str::find` locates the next match, `split_at` cuts a string in two at a byte position, and `String::with_capacity` reserves room up front when you know the final size.

---

`new` passes its needle to `with_markers`, with the square brackets. In `highlight`, settle the match count first (`matches` can tell you) and return the borrowed text straight away when there's nothing to mark. Otherwise build the `String` from a slice of the text that starts as all of it and moves past each match as you copy; whatever is left after the last match still has to go on the end.

<!-- stage: stretch3 -->
Two separate problems are being solved here. Several highlighters need to own the same `Stats` at once, and `highlight` needs to change those stats through a `&self`. Band practice solved both, with one tool each, nested one inside the other. Not every highlighter has stats.

---

`Rc::clone` makes another handle on the same value, and `borrow_mut()` on a `RefCell` gives a mutable guard through a shared reference. A field that may or may not be there is an `Option`. `with_stats` changes `self` and gives it back, which needs `mut self`.

---

The new field starts empty in `with_markers`, and `with_stats` fills it with a clone of the handle it was given. In `highlight`, the stats are updated once the match count is known and before the early return for text with no match, or a search that finds nothing won't count. Keep the guard in a block of its own, or a single statement, so the `RefCell` is free again straight away.
