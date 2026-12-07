You're running the door at a party, and the library behind the clipboard has problems. It lets the same guest in twice, the host's seating report comes out in a different order every time it's printed, and some functions report success without doing anything at all. Most of these bugs come from storing things in the wrong kind of collection. The tests are right; the code is wrong.

<!-- stage: core -->
`src/lib.rs` has a `Door` that keeps everyone inside in a `Vec<String>`. Its methods, with the signatures they keep:

```rust
impl Door {
    pub fn new() -> Self
    pub fn arrive(&mut self, name: &str) -> bool
    pub fn leave(&mut self, name: &str) -> bool
    pub fn is_inside(&self, name: &str) -> bool
    pub fn headcount(&self) -> usize
}
```

The doc comments say what each should do. Run the tests: a guest who arrives twice is let in twice, counted twice, and still inside after they've left.

```rust
let mut door = Door::new();
door.arrive("Asha");     // true
door.arrive("Asha");     // false: she's already inside
door.headcount();        // 1
door.leave("Asha");      // true
door.is_inside("Asha");  // false
```

You could patch `arrive` with a check, but the real problem is that a `Vec` is the wrong shape for "who is inside". A person is either in or out, with no order and no duplicates, and that is a set. Change the field to a `HashSet<String>` from `std::collections`. A `HashSet` holds each value at most once, and its methods tell you what happened: look at what `insert` and `remove` return in the [HashSet docs](https://doc.rust-lang.org/std/collections/struct.HashSet.html).

When you change the field, the compiler stops in `arrive` and `leave`. `push` doesn't exist on a `HashSet`. In `leave`, `self.inside[i]` fails with "cannot index into a value of type `HashSet<String>`", and `remove(i)` with "mismatched types", because a set has no positions: it removes by value, not by index. All three are code to replace, not to work around. Keep the struct's `#[derive(Debug, Default)]`: an empty `HashSet` is its default, so `new` keeps working.

Four tests pass already. They cover the cases where nobody turns up twice, and they should keep passing.

This stage also checks that `src/lib.rs` uses a `HashSet`.

<!-- stage: stretch1 -->
The host's seating report is in `src/stretch1.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`, below the doc comment at the top:

```rust
pub mod stretch1;
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Table(pub u32);

pub fn seating_report(seats: &[(&str, Table)]) -> Vec<String>
```

The report should have one line per table, lowest table number first, with that table's guests in the order they were seated:

```rust
seating_report(&[("Ben", Table(2)), ("Asha", Table(10)), ("Cal", Table(2))])
// ["Table 2: Ben, Cal", "Table 10: Asha"]
```

The lines are right but their order isn't. Run the tests two or three times and compare the failure messages: the order changes from run to run. The code groups the guests in a `HashMap<Table, Vec<String>>` and then loops over the map, and a `HashMap` makes no promise about the order its loop visits the keys.

Fix it with the right collection. `std::collections::BTreeMap` has the same `new`, `get_mut` and `insert` as a `HashMap`, and a loop over it always visits the keys in sorted order. Sorting the finished lines is not the fix: as text, `"Table 10"` comes before `"Table 2"`.

Expect one kind of compiler error after the switch, reported more than once: "the trait bound `Table: Ord` is not satisfied". A `BTreeMap` keeps its keys sorted, so it has to know how to put two keys in order. Add `PartialOrd` and `Ord` to the derive line on `Table`. For a tuple struct, the derived order compares the number inside.

This stage also checks that `src/stretch1.rs` uses a `BTreeMap`.

<!-- stage: stretch2 -->
Add `pub mod stretch2;` to `lib.rs`. This module checks who came through the door against the guest list. Both are sets of names:

```rust
pub fn no_shows(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String>
pub fn gatecrashers(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String>
pub fn invited_and_inside(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String>
```

- `no_shows`: everyone on the list who isn't inside.
- `gatecrashers`: everyone inside who isn't on the list.
- `invited_and_inside`: everyone on the list who is inside.

```rust
// list: Asha, Ben, Cal, Dee        inside: Asha, Cal, Zed
no_shows(&list, &inside)            // {"Ben", "Dee"}
gatecrashers(&list, &inside)        // {"Zed"}
invited_and_inside(&list, &inside)  // {"Asha", "Cal"}
```

All three are wrong. Each is a hand-written loop, and it's easy to lose track of which set a loop walks through and which one it checks. Rather than untangle the loops, replace each with the set operation that says what it means. `HashSet` has [`difference`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.difference) and [`intersection`](https://doc.rust-lang.org/std/collections/struct.HashSet.html#method.intersection), and both hand you each name as a `&String`, which you can walk through with a `for` loop.

<!-- stage: stretch3 -->
Add `pub mod stretch3;` to `lib.rs`. Guests on the list can bring friends. The plus-ones are a `HashMap<String, Vec<String>>`: every guest on the list has an entry, which is empty if they're coming alone, and a name with no entry isn't on the list.

```rust
pub fn add_plus_one(plus_ones: &mut HashMap<String, Vec<String>>, guest: &str, friend: &str) -> bool
pub fn badge(plus_ones: &HashMap<String, Vec<String>>, guest: &str) -> String
```

```rust
// plus_ones: Asha with nobody, Ben with nobody
add_plus_one(&mut plus_ones, "Asha", "Zed");   // true; Asha is bringing Zed
add_plus_one(&mut plus_ones, "Mo", "Yan");     // false; Mo isn't on the list
badge(&plus_ones, "Asha");                     // "Asha +1"
badge(&plus_ones, "Ben");                      // "Ben"
badge(&plus_ones, "Mo");                       // "Mo (not on the list)"
```

Both functions start with the same line, a lookup ending in `.cloned().unwrap_or_default()`. It always gives you a `Vec` to work with, which is exactly the problem: it hides the difference between "on the list with no friends" and "not on the list", and the `Vec` it gives you is a copy.

Replace that line in each function with a lookup that deals with the missing case itself. Two forms do that without a full `match`:

```rust
if let Some(x) = maybe { /* x is here */ } else { /* it wasn't */ }

let Some(x) = maybe else { return /* something */; };
// x is here, for the rest of the function
```

The `else` block in the second form must leave the function. To change the `Vec` inside the map rather than a copy, look it up with `get_mut`.

This stage also checks that `src/stretch3.rs` uses `if let`.
