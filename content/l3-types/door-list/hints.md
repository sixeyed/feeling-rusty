<!-- stage: core -->
Follow Asha through the starter. What does `arrive` do with her name the second time, and how many copies of it does `leave` take out again?

---

A `HashSet<String>` (`use std::collections::HashSet;`) stores each value at most once. `insert` adds a value and returns `true` if it wasn't there already, `false` if it was. `remove` returns `true` if the value was there to remove. `contains` and `len` work as they do on a `Vec`, and `contains` accepts a `&str` directly for a set of `String`s.

---

Change the `inside` field's type and add the `use` line; nothing else in the struct or in `new` changes. Then look at each method's doc comment next to the return values from hint 2: `arrive` and `leave` each become one `HashSet` call whose result is already the `bool` the method promises, so the `push` and `true` lines and the whole index loop in `leave` go. `is_inside` no longer needs a `String` built from the name.

<!-- stage: stretch1 -->
Put a `println!` of the report in a test, or just compare the failure messages from two runs. The lines are always the same; only their order moves. Where does the order of the lines come from?

---

A `HashMap` decides where each key goes from its hash, and the hasher Rust uses by default is seeded with random numbers, so a loop over the map visits the keys in an order that can differ from one run of the program to the next. A `BTreeMap` stores its keys in sorted order, and a loop over it visits them smallest first. Its keys must be `Ord`, which you can derive.

---

In `src/stretch1.rs`, `HashMap` appears three times: the `use` line, the variable's type and the `new` call. Each becomes `BTreeMap`, and the loop over `&tables` stays as it is. Then extend the derive line on `Table` with the two traits the compiler names. The `get_mut` and `insert` calls don't change.

<!-- stage: stretch2 -->
Pick one function and say in words which set its loop walks through and which set it checks each name against. Then compare that with the doc comment. For `invited_and_inside`, which names can it possibly leave out?

---

`a.difference(&b)` visits every value in `a` that isn't in `b`; it reads as "a minus b", so the order you name the sets matters. `a.intersection(&b)` visits every value that is in both. Each gives you `&String`s one at a time, so a `for` loop over it can `insert` a clone of each name into a new set.

---

Each function becomes the same three steps: make an empty `HashSet`, loop over one set operation inserting `name.clone()`, return the set. `no_shows` is the guest list minus the people inside, `gatecrashers` is the people inside minus the guest list, and `invited_and_inside` is the intersection of the two (order doesn't matter there). The `contains` checks and the `list.clone()` all go.

<!-- stage: stretch3 -->
Call `add_plus_one` in a test and then look at the map. Then ask what `unwrap_or_default` hands back when the guest has no entry, and what the rest of each function does with it.

---

`plus_ones.get(guest)` is an `Option<&Vec<String>>`, and `None` means "not on the list". `.cloned()` turns the borrowed `Vec` into a copy, so pushing onto it changes nothing in the map, and `.unwrap_or_default()` turns `None` into an empty `Vec`, so a stranger looks like a guest who came alone. `get_mut(guest)` gives an `Option<&mut Vec<String>>` instead, which lets you push onto the `Vec` inside the map.

---

In `add_plus_one`, replace the first line with `let ... else` around `plus_ones.get_mut(guest)`, with the `else` block returning `false`; the `push` and `true` stay, and `friends` no longer needs `mut`. In `badge`, wrap the existing `if friends.is_empty()` block in an `if let Some(friends) = plus_ones.get(guest)`, and give the outer `if let` an `else` that builds the not-on-the-list text. No `.cloned()` is needed in either.
