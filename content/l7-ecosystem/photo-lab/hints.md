<!-- stage: core -->
Read `develop_all` and sort its lines into two piles: the ones that develop a photo, and the ones that only exist to share the photos out between threads and put the prints back in order. Which pile does rayon take off your hands?

---

`par_iter` on a slice gives a parallel iterator, and `map` and `collect` on it look just like `Iterator`'s. Collecting into a `Vec` keeps the slice's order, so nothing has to put the prints back. The methods only appear once `use rayon::prelude::*;` is at the top of the file, and `rayon` is in `Cargo.toml`.

---

Only `develop_all` changes, and nearly all of it goes: the worker count, the counter, the scope and the `Option` slots. The worker's loop, which takes a photo and develops it, is what becomes the parallel iterator's one step. Afterwards, the compiler's unused-import warnings show what else can go from the top of the file.

<!-- stage: stretch1 -->
Combine three single-print summaries by hand, on paper: first the left two and then the third, then the right two first. Do you get the same `prints`? Then try a summary of several prints on the right.

---

A combining step that `reduce` can use treats both sides alike: each is a summary of any number of prints, perhaps none. `Summary::empty()` is the identity, and a closure that returns it is what `reduce` wants first. `sum` needs nothing but numbers.

---

In `Summary::combine`, check each field against a right-hand side of several prints, and of none: the old loop only ever gave it one. In `summarise_all`, the loop's body does two jobs: turning one print into a summary, which becomes a `map`, and combining, which is `reduce`'s step, with what the loop starts from as the identity. `total_ink` is new, and `Print::ink` already does each print's share.

<!-- stage: stretch2 -->
Picture rayon's pieces of the batch, each on its own thread. If none of them may touch a map another one can see, where does each piece put the ink it counts, and when do the pieces' answers meet?

---

`fold` gives each piece its own accumulator, which can be a `HashMap`, and `reduce` merges the accumulators two at a time, starting from an empty map as its identity. For the packing list, look at what rayon's documentation says about equal elements for each of its sorts.

---

`ink_by_order` loses its pool and its lock: the line that adds a print's ink into the locked map becomes `fold`'s step, adding into the piece's own map instead, and merging one map into another is the step `reduce` needs, which may be a small function of its own. `packing_list` is one call to whichever rayon sort keeps equal keys in the order they were in.

<!-- stage: stretch3 -->
The tests can't time anything, so think about what they can see: how often the work runs, what `median` makes of durations they chose, and which of two closures was called.

---

`Instant` measures one run and `black_box` keeps the work from being optimised away. `Duration` is `Ord`, so durations can be sorted like numbers. `FnOnce` closures, as `sequential_or_parallel` takes, can each be called once, which is all it needs.

---

Four places: `time_runs` and `median` in `src/timing.rs`, `sequential_or_parallel` and `develop_batch` in `src/lib.rs`. The one to take care over is `median` with an even number of durations: work out on paper which two positions are the middle for 4 items and for 2, and remember `median` only has `&self`, so the durations it was given stay in the order they ran.
