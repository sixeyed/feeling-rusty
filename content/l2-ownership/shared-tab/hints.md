<!-- stage: core -->
The tests call `join(&mut tab, "Ben")`, and afterwards the caller's tab is exactly as it was. Inside `join`, follow the name `tab` from the top of the function to the `push`. Is it the same thing all the way down?

---

A `&Vec` parameter is a shared borrow: the function may look but not change, so `push` and `remove` won't compile through it. `let mut tab = tab.clone();` makes a whole new `Vec` and gives it the same name, hiding the parameter (shadowing). Everything after that line happens to the new `Vec`, which is dropped when the function returns. To change the caller's `Vec`, the parameter must be `&mut Vec<(String, u32)>`.

---

In both `join` and `leave`, change the parameter type from `&Vec<(String, u32)>` to `&mut Vec<(String, u32)>` and delete the `let mut tab = tab.clone();` line. Nothing else in either body needs to change: `tab.iter()`, `tab.push(..)`, `tab[i]`, `tab.len()` and `tab.remove(i)` all work through a `&mut Vec`.

<!-- stage: stretch1 -->
Read the two compiler warnings. Each points at a variable that is given a new value which nothing ever reads. Where does that variable live, and what happens to it at the end of each trip round the loop?

---

`for (person, mut owed) in tab.clone()` loops over a brand-new `Vec`, and each trip moves one of its `(String, u32)` pairs out into the fresh local variables `person` and `owed`. Adding to `owed` changes that local and nothing else. To change the elements where they are, loop over mutable references to them: `for entry in tab.iter_mut()`.

---

In `add_order`, write `for entry in tab.iter_mut()`, compare `entry.0 == name` and do `entry.1 += price;`. The `return` and the `push` after the loop stay as they are. In `split_round`, loop with `for entry in tab.iter_mut()` and replace both uses of `owed` with `entry.1`. No `mut` is needed on `entry`: the reference itself doesn't change, only what it points at.

<!-- stage: stretch2 -->
In `pay`, the arithmetic is right: the change it returns is always correct. So which value is `entry.1 -= paid` changing, and who can see that value afterwards?

---

`tab[i].clone()` builds a new `(String, u32)` that has nothing to do with the tab. To work on the element where it sits, either borrow it with `let entry = &mut tab[i];` or go through the index each time with `tab[i].1 -= paid;`. A `u32` is `Copy`, so `let amount = tab[f].1;` just reads the number out: there is no borrow left behind and nothing to clone.

---

`pay`: change the line to `let entry = &mut tab[i];` and leave the rest. `cover`: delete the last four lines before `true` and write three statements. Read the friend's amount into a local with `let amount = tab[f].1;`, set `tab[f].1 = 0;`, then `tab[p].1 += amount;`. In that order it also does the right thing when `p` and `f` are the same person.

<!-- stage: stretch3 -->
Look at how `close` calls its helpers, and at what type each helper's parameter is. When `remove_settled` returns, where is the `Vec` it has just tidied up?

---

A parameter of type `Vec<(String, u32)>` owns its argument. The `Vec` moves in, and when the function ends it is dropped, changes and all. There are two ways to get the work back out: borrow the caller's `Vec` with a `&mut` parameter, so there is only ever one `Vec`, or return the `Vec` at the end and have the caller keep the result. For clippy: `u32` is `Copy`, so `.clone()` on one is noise (`clone_on_copy`), and a parameter that never adds or removes elements should be a slice, `&mut [(String, u32)]`, not a `&mut Vec` (`ptr_arg`).

---

Make the helpers `fn remove_settled(tab: &mut Vec<(String, u32)>)` and `fn add_tip(tab: &mut [(String, u32)], percent: u32)`; their bodies work unchanged apart from one clone. In `close`, call `remove_settled(tab);` and `add_tip(tab, tip_percent);` with no `&mut` and no clone, because `tab` is already a `&mut` reference. Remove `.clone()` from `entry.1` in two places and from `tip_percent`. Keep `entry.0.clone()` in `settled_names`: the result needs `String`s of its own.
