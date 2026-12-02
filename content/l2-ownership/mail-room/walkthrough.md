<!-- stage: core -->
A `String` or a `Vec` has one owner at a time. When you pass one to a function by value it *moves*: the function's parameter becomes the owner, and the caller's variable can't be used again. Borrowing is how you avoid that. `&shelf` lends the shelf for reading, `&mut shelf` lends it for changing, and in both cases it is still the caller's when the function returns.

`is_waiting` only reads, so both parameters are shared borrows. `check_in` shows two different choices in one signature. The shelf is `&mut Vec<String>`, because pushing changes it and the caller wants it back. The parcel is a plain `String`, because the shelf is going to keep it: `push` moves the `String` into the `Vec`, and no text is copied. If the parameter were `&str` you'd have to write `shelf.push(parcel.to_string())`, making a second copy of text the caller was about to throw away.

`mark_fragile` takes ownership and returns it. Writing `mut` before the parameter name doesn't change the signature; it only says that this function, now the owner, intends to change its value. `push_str` extends the same `String`, and returning it moves it back to the caller.

```rust
const FRAGILE: &str = " [FRAGILE]";

pub fn is_waiting(shelf: &[String], label: &str) -> bool {
    for parcel in shelf {
        if parcel == label {
            return true;
        }
    }
    false
}

pub fn check_in(shelf: &mut Vec<String>, parcel: String) -> usize {
    shelf.push(parcel);
    shelf.len()
}

pub fn mark_fragile(mut parcel: String) -> String {
    if !parcel.ends_with(FRAGILE) {
        parcel.push_str(FRAGILE);
    }
    parcel
}
```

The classic mistake is using a value after it has moved. Try `shelf.push(parcel); println!("{parcel}");` and the compiler says "borrow of moved value" and points at both lines. That error is the ownership rule doing its job: the text now belongs to the shelf. `mark_fragile` could also have been written as `fn mark_fragile(parcel: &mut String)`, changing the caller's `String` in place; both are reasonable, and take-and-return reads nicely when the caller is passing a value along a chain, as the tests do when they mark a parcel and then check it in. `shelf.contains(...)` and `shelf.iter().any(...)` are shorter ways to write the search loop that you'll meet later.

<!-- stage: stretch1 -->
The method is the same for every parameter: what does the function do with it, and what does the caller want afterwards?

`count_for` reads the shelf and the name, and the caller keeps both, so both are shared borrows. For text, `&str` is the better borrow than `&String`: a `&String` turns into a `&str` automatically, but a literal like `"Asha"` can't turn into a `&String`, and the tests pass both.

`relabel` has all three kinds in one signature. The shelf is changed in place: `&mut`. The old label is only compared: `&str`. The new label is going to be stored, so it comes in by value and is moved into position with `*parcel = new`, which also frees the old text. Taking `new: &str` would compile only with a `to_string()`, a copy the caller didn't need.

`dispatch` takes the van by value because the brief wants the van to be unusable afterwards. Mechanically, a borrow would have been enough to build the manifest; taking ownership is a design decision, and the compiler enforces it for you. `for parcel in van` then consumes the `Vec`, giving you each `String` in turn, and everything is freed when the function ends.

```rust
pub fn count_for(shelf: &[String], name: &str) -> usize {
    let mut count = 0;
    for parcel in shelf {
        if parcel.starts_with(name) {
            count += 1;
        }
    }
    count
}

pub fn relabel(shelf: &mut [String], old: &str, new: String) -> bool {
    for parcel in shelf.iter_mut() {
        if *parcel == old {
            *parcel = new;
            return true;
        }
    }
    false
}

pub fn dispatch(van: Vec<String>) -> String {
    let mut manifest = format!("Dispatched {}", van.len());
    for parcel in van {
        manifest.push_str(" [");
        manifest.push_str(&parcel);
        manifest.push(']');
    }
    manifest
}
```

`iter_mut()` gives a `&mut String` for each parcel, and `*parcel` is the `String` it points at. If you leave out the `return true;`, the compiler complains that `new` was "moved in previous iteration of loop": a value can only be moved once, and without the `return` it can't tell that the loop stops. An index loop with `shelf[i] = new;` works just as well. `relabel` never changes the length of the shelf, so `&mut [String]` is enough, though `&mut Vec<String>` passes the tests too.

<!-- stage: stretch2 -->
Both functions change collections the caller keeps, so every collection parameter is `&mut Vec<String>`. They need the `Vec` itself and not a slice, because they change its length.

The lesson is in getting parcels out. `collected.push(shelf[i])` fails with "cannot move out of index of `Vec<String>`": indexing is a way of looking at an element, and if it let you move the `String` out, the `Vec` would be left with a slot that owns nothing. `shelf[i].clone()` would compile, but that makes a second parcel and leaves the first on the shelf. The methods that really transfer ownership are the ones that also repair the `Vec`: `remove(i)` and `pop()` take one element out and hand it to you, and `append` moves the lot.

```rust
pub fn unload(van: &mut Vec<String>, shelf: &mut Vec<String>) -> usize {
    let moved = van.len();
    shelf.append(van);
    moved
}

pub fn collect_for(shelf: &mut Vec<String>, name: &str) -> Vec<String> {
    let mut collected = Vec::new();
    let mut position = 0;
    while position < shelf.len() {
        if shelf[position].starts_with(name) {
            collected.push(shelf.remove(position));
        } else {
            position += 1;
        }
    }
    collected
}
```

In `unload`, `van` is already a `&mut Vec<String>`, which is what `append` wants, so it is passed straight on. A common first attempt is `for parcel in van { shelf.push(parcel); }`, which fails with mismatched types: looping over a `&mut Vec<String>` lends you each element as a `&mut String`; it doesn't give them away.

In `collect_for`, the trap is the position. After `remove(position)` the following parcels slide down by one, so the next one to check is at the same position. Adding one every time round skips the neighbour of each parcel you collect, and the side-by-side test catches that. A `for i in 0..shelf.len()` loop has a second problem: the range is fixed at the start, so it runs off the end of the shrinking shelf and panics.

About the question in the brief: Rust allows only one `&mut` to a value at a time. `unload(&mut van, &mut shelf)` is fine because they are two separate values. `unload(&mut shelf, &mut shelf)` is rejected with "cannot borrow `shelf` as mutable more than once at a time", so inside the function you can rely on `van` and `shelf` being different collections. The returned `Vec` is the take-and-return idea from the core stage going one way only: ownership of those parcels passes from the shelf to the caller.

<!-- stage: stretch3 -->
A returned reference has to point at something that will still exist after the function returns, which in practice means something the function was lent. That's why all three parameters are borrows. Try `fn recipient(label: String) -> &str` and the compiler says the return type "contains a borrowed value, but there is no value for it to be borrowed from": the `String` would be freed at the end of the function, and the reference would point at nothing.

The second decision is which borrow. `&String` and `&Vec<String>` only accept exactly those types. `&str` and `&[String]` accept everything they do, plus literals, arrays and parts: `&label` and `&shelf` convert automatically, and `&shelf[1..]` is already a slice. So for read-only parameters the slice types are the ones to choose, and you give up nothing by doing it.

```rust
pub fn recipient(label: &str) -> &str {
    match label.find(':') {
        Some(colon) => &label[..colon],
        None => label,
    }
}

pub fn oldest(shelf: &[String]) -> &str {
    match shelf.first() {
        Some(label) => label,
        None => "",
    }
}

pub fn overflow(shelf: &[String], capacity: usize) -> &[String] {
    if shelf.len() > capacity {
        &shelf[capacity..]
    } else {
        &[]
    }
}
```

Nothing is copied here. `&label[..colon]` is a pointer into the caller's label plus a length; `&shelf[capacity..]` is the same idea for parcels. In `oldest`, `shelf.first()` gives a `&String`, which becomes a `&str` because that is what the function returns, and the literal `""` is text built into the program, so a reference to it is always valid.

`shelf[0]` would panic on an empty shelf, which is why `oldest` uses `first()`; `shelf.get(0)` does the same job. `&shelf[capacity..]` is fine when `capacity` equals the length (you get an empty slice) but panics when it is larger, hence the check.

The borrow lasts as long as the result is in use. While a caller holds `let name = recipient(&label);`, the label can't be changed or moved, and the compiler will refuse a `check_in(&mut shelf, label)` that comes before the last use of `name`. That is the guarantee that makes handing out pieces safe: a borrowed part can never outlive, or be pulled out from under by, the thing it was borrowed from.
