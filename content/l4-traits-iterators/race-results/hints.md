<!-- stage: core -->
Read each loop as a pipeline. Where do the items come from, which `if` decides what's kept, what goes into `push`, and what is built at the end? Each of those is one step of a chain.

---

The loop over the slice becomes `iter()`. An `if` around the `push` becomes `filter`. What's pushed, when it isn't the item itself, becomes `map`; when it's a copy of the item, `copied` or `cloned`. The `Vec` built at the end becomes `collect`. In `filter`, the closure's argument is a reference to the item, so a number arrives as `&&u32` or `&u32`, and you compare it with `*` or by writing the pattern `|&time|`.

---

`finishers` is the one to change first, because the tests won't compile until its return type is the `impl Iterator` from the brief; its body is the same chain as the others without the `collect`, since the caller does that now. In `non_finishers`, the `if` and the `bib` that's pushed are two steps. In `club_runners`, the `clone()` inside the `push` is the step that turns `&Runner` into `Runner`. In `times_under`, the `&time` pattern in the loop is the step that turns `&u32` into `u32`; put it before the `filter` or after, and write the comparison to suit.

<!-- stage: stretch1 -->
Each loop here keeps something as it goes: the best so far, whether it has found what it's looking for, a running total. Which iterator method keeps that for you?

---

`min_by_key` for the fastest, `find` for a lookup, `all` for "every one", and `fold` for anything that carries more than one value through the items. `finishers` from the core already leaves out the runners with no time. A `fold` can carry a tuple, and a tuple pattern can take it apart in the closure's arguments: `|(a, b), x|`.

---

`winner` starts from `finishers`, so the key never meets a missing time. In `club_all_finished`, the club test and the time test are two steps: one decides which runners to look at, the other asks the question of each. In `average_time`, the two `let mut` variables become the `fold`'s starting value, and the two `+=` lines become what its closure gives back; the `checked_div` line stays.

<!-- stage: stretch2 -->
Every loop here builds a collection and is the same shape as the core's push loops. What changes is the collection at the end. How does `collect` know which one to build?

---

`collect` builds anything that implements `FromIterator`: `HashMap` from `(key, value)` tuples, `HashSet` from values, `String` from strings, and `Result<Vec<T>, E>` from `Result<T, E>`s. The return type, a typed `let`, or the turbofish `collect::<Type>()` tells it which. `Option::map` turns a `Some` into a different `Some`, which suits a `filter_map` closure.

---

In `names_by_bib`, what's inserted becomes a `map` step that makes a tuple. In `club_count`, the `HashSet` is never returned, so the return type can't tell `collect` to build one: something else in your code has to name it. In `results_sheet`, the `if let` and the `format!` together are one `filter_map` step, and the `push_str`s are the `collect`. In `parse_times`, the line with `?` becomes a `map` step that gives a `Result` for each entry, and the `Ok(times)` at the end becomes the `collect`, into the return type.

<!-- stage: stretch3 -->
For `confirmed_bibs` and `free_bibs`, the loop's `break` is the important line: it stops the work early. Which iterator method stops a chain after a number of items? For the other two, think about what each needs from the field: to change the runners where they are, or to keep parts of them for good.

---

`take(n)` stops after `n` items, and the steps before it only run for the items it asks for. `(from..)` counts up forever, and `take` is what ends it. `iter_mut()` yields `&mut Runner`, and `for_each` runs a closure on each item. `into_iter()` on a `Vec` yields each `Runner` by value. `Option::as_mut` turns a `&mut Option<u32>` into an `Option<&mut u32>`.

---

In `confirmed_bibs`, the loop's `bibs.len() == count` is the counting: think about which step of the chain should be doing it, and what that step should be counting. In `free_bibs`, the inner loop that sets `taken` is a question about every runner, asked inside the closure of the step that keeps the free numbers. In `adjust_times`, the `if let` on `runner.seconds` is what leaves runners with no time alone, and it carries over unchanged into the chain. In `finisher_names`, the `if` and the name that's pushed are the two steps, as in the core's `non_finishers`; the starter's `&runners` and `clone()` are the parts that go, because the function owns the field.
