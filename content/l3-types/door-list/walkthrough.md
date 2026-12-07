<!-- stage: core -->
The starter's `arrive` pushes every name it's given, so a guest who comes through twice is in the `Vec` twice. Everything else follows from that: `headcount` counts both copies, and `leave` removes the first copy and stops, so the second copy keeps the guest "inside" after they've gone home.

You could patch it. `arrive` could check `contains` before pushing, and `leave` could remove every copy. But every method would then be enforcing a rule, "no duplicates", that the data structure knows nothing about, and the next method someone adds has to remember it too. A `HashSet` makes the rule part of the type: it cannot hold the same value twice.

```rust
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct Door {
    inside: HashSet<String>,
}

impl Door {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.inside.insert(name.to_string())
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.inside.remove(name)
    }

    pub fn is_inside(&self, name: &str) -> bool {
        self.inside.contains(name)
    }

    pub fn headcount(&self) -> usize {
        self.inside.len()
    }
}
```

`insert` returns whether the value was new, and `remove` returns whether it was there, which are exactly the answers `arrive` and `leave` promise. When the collection's own return values match your function's, the function becomes one line, and that's usually a sign you picked the right collection.

`contains(name)` and `remove(name)` take a `&str` even though the set holds `String`s. A `String` can be looked up by the `&str` it holds, so there's no need to build a new `String` just to search. The starter's `contains(&name.to_string())` did that on every call.

A `HashSet` also finds a name without walking the whole collection, while `Vec::contains` checks every element in turn. For a party it hardly matters; for a stadium it would.

What you give up is order: a `HashSet` doesn't remember who arrived first. Nothing here needed that, but the next stage is about what happens when order does matter.

<!-- stage: stretch1 -->
Every line of the report was right; only the order moved. The lines come out in whatever order the loop visits the map's keys, and for a `HashMap` the standard library documents that order as arbitrary. In practice the default hasher is seeded with random keys, so two maps with the same contents, in one run or in different runs, will usually iterate in different orders. Code that happens to work with three entries can fail the next time it runs. That's why these tests use at least ten tables: the chance of a shuffled order matching the sorted one by luck is about one in three and a half million.

A `BTreeMap` keeps its keys sorted, and its documentation guarantees that iteration visits them in ascending order. Swapping it in is the whole fix:

```rust
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Table(pub u32);

pub fn seating_report(seats: &[(&str, Table)]) -> Vec<String> {
    let mut tables: BTreeMap<Table, Vec<String>> = BTreeMap::new();
    for (name, table) in seats {
        match tables.get_mut(table) {
            Some(names) => names.push(name.to_string()),
            None => {
                tables.insert(*table, vec![name.to_string()]);
            }
        }
    }
    let mut lines = Vec::new();
    for (table, names) in &tables {
        lines.push(format!("Table {}: {}", table.0, names.join(", ")));
    }
    lines
}
```

The two maps want different things from their keys. A `HashMap` key needs `Hash` and `Eq`, so it can be hashed and compared for equality. A `BTreeMap` key needs `Ord`, so any two keys can be put in order, and `Ord` needs `PartialOrd` and `Eq` alongside it. Deriving them on a tuple struct compares the fields, so `Table(2) < Table(10)`. `Hash` is no longer needed; leaving it costs nothing.

The tempting alternative is `lines.sort()` at the end. That sorts text, and as text `"Table 10: Jo"` comes before `"Table 2: Ben"`, which is what the test with tables 1 to 100 checks. Sorting the keys before building the lines would work, but then every caller has to remember to do it. With a `BTreeMap` the order is part of the type.

The trade: `HashMap` lookups are usually a little faster. Reach for `BTreeMap` when you need sorted output or "everything between these two keys".

<!-- stage: stretch2 -->
The starter's three loops each looked reasonable, and each answered a different question from the one in its doc comment. `no_shows` walked through the people inside and kept those not on the list, which is the gatecrashers. `gatecrashers` walked through the list and kept those not inside, which is the no-shows. `invited_and_inside` started from the whole list and added everyone inside, which is everyone who appears anywhere: the union, not the intersection.

These are the standard set operations, and `HashSet` has them built in:

```rust
pub fn no_shows(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for name in list.difference(inside) {
        names.insert(name.clone());
    }
    names
}

pub fn gatecrashers(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for name in inside.difference(list) {
        names.insert(name.clone());
    }
    names
}

pub fn invited_and_inside(list: &HashSet<String>, inside: &HashSet<String>) -> HashSet<String> {
    let mut names = HashSet::new();
    for name in list.intersection(inside) {
        names.insert(name.clone());
    }
    names
}
```

`list.difference(inside)` reads as "list minus inside", so the question each function answers is written in one place, where a reviewer can check it against the doc comment. Difference is the one to be careful with: swap the two sets and you get the other answer, which is exactly the bug the starter had twice. Intersection gives the same names either way round. There is also `union`, the operation the starter's third function wrote by accident, and `symmetric_difference`, for names in one set or the other but not both.

The set operations borrow both sets and hand back `&String`s, so each name has to be cloned into the new set that the function returns.

Once you meet iterators properly, in level 4, each body shrinks to one line: `list.difference(inside).cloned().collect()`. `cloned` turns each `&String` into a `String`, and `collect` builds whatever collection the return type asks for.

<!-- stage: stretch3 -->
Both functions began with this line:

```rust
let mut friends = plus_ones.get(guest).cloned().unwrap_or_default();
```

It reads well and does two quiet things. `.cloned()` copies the `Vec` out of the map, so `add_plus_one` pushed onto a copy that was dropped when the function returned. And `.unwrap_or_default()` turned "no entry" into an empty `Vec`, so a stranger was treated exactly like a guest who came alone. `add_plus_one` said yes to Mo, and `badge` printed his name as if he were invited.

`unwrap_or_default` is the right tool when a missing value really does mean "zero" or "empty", as with a word count. Here, missing means "not on the list", and the function has to say so. That calls for a lookup that handles the `None` case itself:

```rust
pub fn add_plus_one(
    plus_ones: &mut HashMap<String, Vec<String>>,
    guest: &str,
    friend: &str,
) -> bool {
    let Some(friends) = plus_ones.get_mut(guest) else {
        return false;
    };
    friends.push(friend.to_string());
    true
}

pub fn badge(plus_ones: &HashMap<String, Vec<String>>, guest: &str) -> String {
    if let Some(friends) = plus_ones.get(guest) {
        if friends.is_empty() {
            guest.to_string()
        } else {
            format!("{guest} +{}", friends.len())
        }
    } else {
        format!("{guest} (not on the list)")
    }
}
```

`get_mut` hands back a `&mut Vec<String>` pointing into the map, so the `push` lands where later calls will see it. `friends` doesn't need `mut`: the reference stays the same, and only the `Vec` it points at changes.

The two forms suit different shapes. `let ... else` fits when the missing case means "give up now" and the rest of the function works with the value, unindented. `if let ... else` fits when both cases produce a result, as in `badge`. Both are shorter ways to write a `match` with a `Some(friends)` arm and a `None` arm. A `match` works too, but this stage checks for at least one `if let`.

Its relative `while let` keeps looping for as long as a pattern matches, such as `while let Some(name) = queue.pop()`, which works through a `Vec` until it's empty.
