<!-- stage: core -->
The failing tests all say the same thing: after `join` or `leave`, the caller's tab is unchanged. The return values are right, though, so the logic runs. It is running on something else.

The parameter is the clue. `tab: &Vec<(String, u32)>` is a shared borrow, and you can't `push` or `remove` through one. That is the compile error the author hit. The honest fix was to ask for more permission, with `&mut`. What they wrote was this:

```rust
let mut tab = tab.clone();
```

It makes a complete second `Vec`, with a copy of every name, and gives it the same name as the parameter. From that line down, `tab` means the copy. The function looks through it, changes it, and at the closing brace the copy is dropped. The test still compiles because a `&mut Vec` can always be passed where a `&Vec` is wanted, so nothing warned anyone.

The fix is to say what the function needs in its signature, and delete the line:

```rust
pub fn join(tab: &mut Vec<(String, u32)>, name: &str) -> bool {
    for entry in tab.iter() {
        if entry.0 == name {
            return false;
        }
    }
    tab.push((name.to_string(), 0));
    true
}

pub fn leave(tab: &mut Vec<(String, u32)>, name: &str) -> u32 {
    let mut i = 0;
    while i < tab.len() {
        if tab[i].0 == name {
            let entry = tab.remove(i);
            return entry.1;
        }
        i += 1;
    }
    0
}
```

Nothing else changes. Method calls reach through the reference by themselves, so `tab.push(..)` on a `&mut Vec` pushes onto the caller's `Vec`.

The lesson to keep is how to read a borrow checker error. "Cannot borrow as mutable" does not mean "get yourself a value you are allowed to mutate". It means the function hasn't been given the access it needs, and the place to fix that is the parameter list. A clone always satisfies the compiler, because you own the clone outright, and that is exactly why it is dangerous here: the program is now legal and wrong. `name.to_string()` is a different matter. The tab has to own the name it stores, so that copy is the point.

<!-- stage: stretch1 -->
The compiler tells you about this one before any test runs: `unused variable: owed`, twice. A value is worked out, stored in `owed`, and never looked at again. That is a fair description of the bug.

```rust
for (person, mut owed) in tab.clone() {
```

Two things happen in this line. `tab.clone()` builds a second `Vec`. Then the `for` loop takes ownership of that `Vec` and, on each trip, moves one pair out of it into the new local variables `person` and `owed`. So `owed += price` changes a local that lives for one iteration. It is a copy of a number inside a copy of the tab.

You can guess how it got that way. `for (person, owed) in tab` is the natural first try, and it nearly works, but the loop uses up the `&mut` reference and the `push` after it is rejected. Cloning makes that error go away. Then `owed += price` is rejected because `owed` isn't mutable, and adding `mut` silences that too.

What the loop needs is a mutable reference to each element in place, which is what `iter_mut()` hands out:

```rust
pub fn add_order(tab: &mut Vec<(String, u32)>, name: &str, price: u32) {
    for entry in tab.iter_mut() {
        if entry.0 == name {
            entry.1 += price;
            return;
        }
    }
    tab.push((name.to_string(), price));
}

pub fn split_round(tab: &mut [(String, u32)], price: u32) {
    if tab.is_empty() {
        return;
    }
    let people = tab.len() as u32;
    let share = price / people;
    let mut spare = price % people;
    for entry in tab.iter_mut() {
        entry.1 += share;
        if spare > 0 {
            entry.1 += 1;
            spare -= 1;
        }
    }
}
```

`entry` is a `&mut (String, u32)`, and `entry.1 += price` writes through it into the tab. The borrow that `iter_mut()` takes ends with the loop, so the `push` afterwards is fine.

`split_round` hides its copy behind a different name: `to_vec()` on a slice is `clone()` on a `Vec`. Copies don't always announce themselves, so when a change goes missing, check what the loop is really iterating over.

A loop over indexes, `tab[i].1 += share`, also works and is a fair fix. You could also write `for (_, owed) in tab.iter_mut()` and then `*owed += share`, where the `*` means "the number this reference points at".

<!-- stage: stretch2 -->
`pay` returns the right change every time and the tab never moves, so the sums are correct and are being done on the wrong value.

```rust
let mut entry = tab[i].clone();
```

Without the clone, `let mut entry = tab[i];` tries to move a `(String, u32)` out of the slice, which would leave a hole, so Rust refuses. The error message offers two ways out, borrowing or cloning, and the author picked the wrong one. The clone is a new pair: subtracting from it does nothing to the tab. Borrow the element instead and the same lines work on the real one:

```rust
pub fn pay(tab: &mut [(String, u32)], name: &str, amount: u32) -> u32 {
    match position(tab, name) {
        Some(i) => {
            let entry = &mut tab[i];
            let paid = if amount > entry.1 { entry.1 } else { amount };
            entry.1 -= paid;
            amount - paid
        }
        None => amount,
    }
}
```

`cover` has a better excuse. It wants to change two elements, and `let a = &mut tab[p]; let b = &mut tab[f];` is rejected: two mutable borrows of one slice at once, and the compiler can't tell that `p` and `f` differ (here they might not). Two clones compile, and then the transfer happens between two temporary pairs.

The way out is to notice that you never needed two references. The only thing that travels from one entry to the other is a `u32`, and `u32` is `Copy`: reading it gives you the number, with no borrow left behind.

```rust
    let amount = tab[f].1;
    tab[f].1 = 0;
    tab[p].1 += amount;
    true
```

Each line borrows the slice for a moment and lets go before the next one starts, so there is never more than one borrow alive.

The order matters. `tab[p].1 += tab[f].1; tab[f].1 = 0;` looks equivalent, but when someone covers themselves it doubles their debt and then wipes it. Taking the amount out first makes that case come out unchanged, which is what the last test checks.

This is the pattern to remember when the borrow checker won't let you hold two things at once: copy out the small plain values you need, then do the writes one at a time.

<!-- stage: stretch3 -->
`close` is three sensible lines and two of them do nothing. The helpers are the reason:

```rust
fn remove_settled(mut tab: Vec<(String, u32)>)
```

A `Vec` parameter owns what it is given. Whatever is passed moves in, the function does its tidying, and at the end the `Vec` is dropped. With that signature `remove_settled(tab)` doesn't compile inside `close`, because `tab` there is a `&mut Vec`, not a `Vec`. The compiler's own suggestion for that error is to add `.to_vec()`, which is a clone, so the author can hardly be blamed. But now each helper receives a private copy and destroys it.

There are two honest designs. The helper can borrow, so there is only one `Vec`:

```rust
/// Takes everyone who owes nothing off the tab.
fn remove_settled(tab: &mut Vec<(String, u32)>) {
    let mut i = 0;
    while i < tab.len() {
        if tab[i].1 == 0 {
            tab.remove(i);
        } else {
            i += 1;
        }
    }
}

/// Adds a tip of `percent` per cent to what each person owes, rounded down
/// to a whole penny.
fn add_tip(tab: &mut [(String, u32)], percent: u32) {
    for entry in tab.iter_mut() {
        entry.1 += entry.1 * percent / 100;
    }
}

pub fn close(tab: &mut Vec<(String, u32)>, tip_percent: u32) -> u32 {
    remove_settled(tab);
    add_tip(tab, tip_percent);
    total(tab)
}
```

Or it can keep taking a `Vec` and give it back, `fn remove_settled(mut tab: Vec<..>) -> Vec<..>`, for the caller to store. That suits a caller who owns the `Vec`. `close` only borrows one, so it would still have to clone to make the call and then overwrite the original with `*tab = ...`: two copies of the whole tab for nothing. Borrowing is the better fit here.

`add_tip` never changes the length, so it takes a slice. Clippy's `ptr_arg` insists on it, and a `&mut Vec` is accepted wherever a `&mut [T]` is wanted. `remove_settled` does change the length, so it needs the real `Vec`.

Then the clones, sorted:

- `tab.clone()` twice in `close`: the bug.
- `entry.1.clone()` twice and `tip_percent.clone()`: noise. A `u32` is `Copy`, so using it already copies it. Clippy's `clone_on_copy` flags these.
- `entry.0.clone()` in `settled_names`: needed. The function only borrows the tab but returns a `Vec<String>`, so each name it returns must be a new `String`.

That is the question to ask of every `.clone()`: who needs a second, independent value here? If the answer is nobody, it is either wasted work or a bug.
