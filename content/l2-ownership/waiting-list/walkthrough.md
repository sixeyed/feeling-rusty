<!-- stage: core -->
All three functions are supposed to move names around, and moving is right. What goes wrong is how and when.

`call_next` gets E0507, "cannot move out of index of `Vec<String>`". Indexing only lets you look at an element: if `queue[0]` could give the `String` away, the list would be left with a slot that owns nothing. The compiler offers `&queue[0]` or `.clone()`, and neither is what you want. `remove` is the method that takes an element out, closes the gap and hands you the value, and the original code was already calling it and throwing the result away.

`join_all` gets E0382, "borrow of moved value: `party`". The note explains that `for name in party` calls `into_iter()`, which takes the whole `Vec`. That is what lets each `name` be an owned `String` that can be pushed straight onto the queue, so keep it. The only problem is asking for `party.len()` after the party has gone. Ask first.

`into_groups` gets E0382 as well, with the telling label "value moved here, in previous iteration of loop". `groups.push(group)` gives the group away, and the next time round the loop uses it again. A moved-from variable can't be read, but it can be assigned, and after that it is as good as new.

```rust
pub fn call_next(queue: &mut Vec<String>) -> String {
    queue.remove(0)
}

pub fn join_all(queue: &mut Vec<String>, party: Vec<String>) -> usize {
    let joined = party.len();
    for name in party {
        queue.push(name);
    }
    joined
}

pub fn into_groups(queue: Vec<String>, size: usize) -> Vec<Vec<String>> {
    let mut groups = Vec::new();
    let mut group = Vec::new();
    for name in queue {
        group.push(name);
        if group.len() == size {
            groups.push(group);
            group = Vec::new();
        }
    }
    if !group.is_empty() {
        groups.push(group);
    }
    groups
}
```

Follow the compiler's suggestions instead and see where they lead. `for name in &party` makes each `name` a `&String`, which won't go into a `Vec<String>`, so you clone it, and now every name is copied only to have the original thrown away a moment later. `groups.push(group.clone())` is worse: it compiles, and `group` is never emptied, so the second group contains the first one too. The move error was pointing at a real gap in the code. In `into_groups` the last `groups.push(group)` needs nothing after it, because `group` isn't used again.

<!-- stage: stretch1 -->
Three functions, one rule: while a shared reference into the list is alive, the list can't be changed. A reference is alive from where it is made to the last place it is used, so each fix is about making that span miss the change.

In `move_up` the reference is hidden in the loop. `for entry in queue.iter()` borrows the list for the whole loop, and E0502 is reported for the `remove` and again for the `insert`. The help line says what to do: "consider using an index-based loop instead". With `for position in 0..queue.len()`, each `queue[position]` is a borrow that is finished before `remove` runs. Index loops that change a list's length need care, but this one takes an entry out and puts it back further forward, so the length is constant and nothing behind `position` shifts.

In `admit`, `next` points at the first entry and is used after the pushes. A `push` may move every entry to a bigger block of memory, which would leave `next` pointing at the old one. Building the notice before the loop won't do, because it needs the final length. So borrow later: the first entry is still first after the loop.

In `no_overtaking` the error is E0506, "cannot assign to `queue[_].1` because it is borrowed". `ahead` borrows a whole entry when all the loop wants is its number. A `u32` is `Copy`, so take the number and hold no reference.

```rust
pub fn move_up(queue: &mut Vec<(String, u32)>, limit: u32) -> usize {
    let mut front = 0;
    for position in 0..queue.len() {
        if queue[position].1 > limit {
            let moved = queue.remove(position);
            queue.insert(front, moved);
            front += 1;
        }
    }
    front
}

pub fn admit(queue: &mut Vec<(String, u32)>, arrivals: Vec<String>) -> String {
    let mut wait = queue[queue.len() - 1].1;
    for name in arrivals {
        wait += 10;
        queue.push((name, wait));
    }
    let next = &queue[0];
    format!("{} is next of {}", next.0, queue.len())
}

pub fn no_overtaking(queue: &mut [(String, u32)], index: usize) -> usize {
    let floor = queue[index].1;
    let mut raised = 0;
    let mut i = index + 1;
    while i < queue.len() {
        if queue[i].1 < floor {
            queue[i].1 = floor;
            raised += 1;
        }
        i += 1;
    }
    raised
}
```

Looping over `queue.clone().iter()` in `move_up` does compile. It copies every name in the list to answer a question about numbers, and it leaves you walking one list while editing another, which only works here by luck. An aside for later: when the job is purely to drop entries, `Vec` has `retain`, as in `queue.retain(|entry| entry.1 <= limit)`. The argument is a closure, which comes at level 4.

<!-- stage: stretch2 -->
E0499, "cannot borrow as mutable more than once at a time", doesn't depend on the indexes. The compiler doesn't try to work out whether `a` and `b` are different entries. It sees two `&mut` into one list and stops. So the fix is never to convince it; it is to need only one.

`swap_places` shows E0499 and then two E0507s, because even with both references it couldn't move a `String` out from behind `&mut`: that would leave an entry with no name, however briefly. Slices have a method that exchanges two elements safely, `swap`. It swaps whole entries, and the brief wants the waits left where they were, so swap those back by hand. That is three plain statements, each borrowing the list for an instant, and a `u32` in a temporary.

`merge` doesn't need a reference to the second entry at all, because that entry is leaving. `remove` gives it to you to own, and then one `&mut` to the survivor is all there is. This relies on `gone` being behind `keep`; if it could be in front, `keep` would shift down by one after the removal.

`restagger` carries a `&mut` to the previous entry around the loop, which collides with `&mut queue[i]` (E0499) and with `queue.len()` in the loop condition (E0502). All it reads through `ahead` is the wait, so carry the number instead.

```rust
pub fn swap_places(queue: &mut [(String, u32)], a: usize, b: usize) {
    // Swap the whole entries, then put the two waits back where they were.
    queue.swap(a, b);
    let wait = queue[a].1;
    queue[a].1 = queue[b].1;
    queue[b].1 = wait;
}

pub fn merge(queue: &mut Vec<(String, u32)>, keep: usize, gone: usize) {
    let (name, wait) = queue.remove(gone);
    let first = &mut queue[keep];
    first.0.push_str(" & ");
    first.0.push_str(&name);
    if wait > first.1 {
        first.1 = wait;
    }
}

pub fn restagger(queue: &mut [(String, u32)], gap: u32) {
    if queue.is_empty() {
        return;
    }
    let mut wait = queue[0].1;
    let mut i = 1;
    while i < queue.len() {
        wait += gap;
        queue[i].1 = wait;
        i += 1;
    }
}
```

Cloning both names in `swap_places` compiles and gives the right text, at the cost of two allocations to do something that needs none; the address test catches it. The compiler's own help mentions `split_at_mut`, which cuts a slice into two halves that can each be borrowed mutably, and that is the tool for when you really do need two live `&mut`. Later on, `std::mem::swap` can exchange the two names directly once you have them.

<!-- stage: stretch3 -->
Rust lets you write `let position;` and assign later, on one condition: the compiler must be able to see, from the shape of the code alone, that the variable is assigned before it is read, and assigned only once unless it is `mut`. The note on E0381 says so itself: it "describes possible control-flow paths without evaluating whether branch conditions can actually have the values shown".

In `slot_in`, `position` is only assigned inside an `if` inside a `while`. If the loop never runs, or the `if` is never true, the `insert` would read a variable that holds nothing. That is a real case, not a technicality: it is the arrival with the longest wait, or an empty list. The doc comment says they go at the back, so that is the starting value, and the variable becomes `mut` because the loop may replace it.

In `wait_band` the conditions do cover every number: under 15, under 45, 45 or over. The compiler can't know that, because it doesn't do arithmetic on conditions. To it, a chain that ends in `else if` has a missing path. End with a plain `else` and every path assigns.

`longest_wait` is E0384, "cannot assign twice to immutable variable". Declaring and assigning on separate lines doesn't make a variable changeable; only `mut` does.

```rust
pub fn slot_in(queue: &mut Vec<(String, u32)>, name: &str, minutes: u32) -> usize {
    let mut position = queue.len();
    let mut i = 0;
    while i < queue.len() {
        if queue[i].1 > minutes {
            position = i;
            break;
        }
        i += 1;
    }
    queue.insert(position, (name.to_string(), minutes));
    position
}

pub fn wait_band(queue: &[(String, u32)], index: usize) -> String {
    let minutes = queue[index].1;
    let band = if minutes < 15 {
        "short"
    } else if minutes < 45 {
        "medium"
    } else {
        "long"
    };
    format!("{}: {band} wait", queue[index].0)
}

pub fn longest_wait(queue: &[(String, u32)]) -> String {
    let mut longest = 0;
    let mut i = 1;
    while i < queue.len() {
        if queue[i].1 > queue[longest].1 {
            longest = i;
        }
        i += 1;
    }
    format!(
        "{} has the longest wait: {} minutes",
        queue[longest].0, queue[longest].1
    )
}
```

Changing only the last `else if` to `else` in `wait_band` compiles, and then clippy reports `needless_late_init`, "unneeded late initialization". An `if` is an expression, so let it produce the value: `band` is then never without one, and needs no `mut`. The tempting fix to avoid is `let mut band = "";` at the top. It silences E0381 by inventing a value that should never be seen, and if a condition is wrong one day, the noticeboard quietly shows a blank instead of the compiler telling you.
