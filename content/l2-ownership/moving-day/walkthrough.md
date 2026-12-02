<!-- stage: core -->
Start with the question to ask of every parameter: does the function keep this value, change it, or just look at it? `count_items` looks at a list. `has_item` looks at a list and a name. `box_label` and `manifest` read their inputs to build a new `String`, and keep none of them. So nothing in this section should take ownership.

The owning signatures push a cost onto every caller, and `manifest` is the first to pay. It needs the list three times: to count it, to join it, and to search it. Each `Vec<String>` parameter swallows the list whole, so the only way to use it again is to clone it first. Cloning a `Vec<String>` is not one copy. It allocates a new list buffer and then a new text buffer for every item in it. Searching for glasses also needed `String::from("glasses")`: one more allocation, to produce a value that is compared and thrown away.

With borrowing signatures the bodies barely change, and the waste just falls out:

```rust
pub fn count_items(items: &[String]) -> usize {
    items.len()
}

pub fn has_item(items: &[String], name: &str) -> bool {
    for item in items {
        if item == name {
            return true;
        }
    }
    false
}

pub fn box_label(room: &str, number: u32) -> String {
    format!("{room} #{number}")
}

pub fn manifest(room: &str, number: u32, items: &[String]) -> String {
    let label = box_label(room, number);
    let count = count_items(items);
    let listing = items.join(", ");
    let mut line = format!("{label} ({count}): {listing}");
    if has_item(items, "glasses") {
        line.push_str(" - handle with care");
    }
    line
}
```

Inside `manifest`, `items` is already a `&[String]`, and shared references can be handed out as many times as you like, so it goes to `count_items` and `has_item` as it is. Writing `&items` there would make a reference to a reference.

`manifest` still returns a `String`, and that allocation is honest: the line is new text that did not exist before, so somebody has to own it. The aim is not zero allocations, it is no allocations that buy nothing.

Why `&[String]` and `&str` rather than `&Vec<String>` and `&String`? The slice forms accept more. `&str` takes a literal or a borrowed `String`; `&[String]` takes a `Vec`, an array, or part of either, which is what the `&items[..2]` test relies on. A function that only reads has no use for the extra things a `Vec` or a `String` can do.

<!-- stage: stretch1 -->
This stage is about what a `String` is made of. The value you hold in a variable is small and always the same size: three machine words on the stack, holding a pointer, a length and a capacity. On a 64-bit machine that is 24 bytes, whether the text is `"rug"` or 120,000 characters of bubble wrap; one of the tests checks exactly that with `size_of_val`. The text itself lives in a buffer on the heap, and the pointer says where.

A move copies the three words to their new home and stops using the old ones. The heap buffer is not touched, so a move costs the same for any length of text. A clone is the expensive one: it asks the allocator for a second buffer and copies every byte into it, leaving two `String`s that each own their text.

`as_ptr()` returns the pointer word, which makes the difference visible. Move a `String` into a function, into a `Vec` and back out again, and `as_ptr()` gives the same address all the way. Clone it anywhere on that journey and the address changes.

The starter cloned in all three functions, each time just before dropping the original:

```rust
pub fn load(van: &mut Vec<String>, item: String) {
    van.push(item);
}

pub fn unload(van: &mut Vec<String>, position: usize) -> String {
    van.remove(position)
}

pub fn transfer(from: &mut Vec<String>, to: &mut Vec<String>) {
    to.append(from);
}
```

`load` owns `item`, so it can give it to the van; `push(item.clone())` made a copy and then dropped the original at the closing brace. `unload` cloned the text and then called `remove`, ignoring the fact that `remove` returns the very `String` it takes out. `transfer` cloned every item and then cleared the source, dropping all the originals. `append` moves them instead: the three-word values are copied from one list buffer to the other and no text moves at all.

Without `append`, a loop does the same job: `while !from.is_empty() { to.push(from.remove(0)); }`. It is slower, because each `remove(0)` shuffles the rest of the list down, but every item is still moved.

Notice that the right fix here was not "borrow more". `load` should take its `String` by value, because the van keeps it. Ownership changing hands is free; it is only copies of the heap data that cost.

<!-- stage: stretch2 -->
The three functions in this section share a shape: take a value, build a slightly different one, return it. Taking a `String` and handing a `String` back looks harmless after the last stage, since both moves are cheap. The trouble is in the middle. `format!("{label} [FRAGILE]")` builds its result in a new buffer and the original is dropped. `remove_item` and `tag_all` built a whole new list, with a new text buffer for every item, to make a small change.

A `&mut` borrow says what these functions mean: "let me change your value". The caller keeps ownership throughout, and there is nothing to hand back.

```rust
pub fn mark_fragile(label: &mut String) {
    label.push_str(" [FRAGILE]");
}

pub fn remove_item(items: &mut Vec<String>, name: &str) -> usize {
    let mut removed = 0;
    let mut i = 0;
    while i < items.len() {
        if items[i] == name {
            items.remove(i);
            removed += 1;
        } else {
            i += 1;
        }
    }
    removed
}

pub fn tag_all(items: &mut [String], room: &str) {
    for item in items {
        item.push_str(" (");
        item.push_str(room);
        item.push(')');
    }
}
```

`push_str` writes into the spare capacity of the existing buffer. If there isn't enough room the `String` gets a bigger buffer and moves its text, which is why the tests start with roomy strings: with space available, the address must not change.

`remove_item` can't use a `for` loop, because that would borrow the list for the whole loop and `remove` needs to change it. The index loop has one trap: after `items.remove(i)` the next item is now at position `i`, so only step forward when you didn't remove. Step forward every time and you skip the second of two neighbouring matches, which one of the tests is there to catch. The survivors slide down inside the same list buffer, and since sliding a `String` is a move, their text stays put. Experienced Rust developers would write `items.retain(|item| item != name)`, which uses a closure, something you'll meet later.

`tag_all` takes `&mut [String]`, not `&mut Vec<String>`. A mutable slice lets you change the elements but not the length, which is all this function needs, and it means callers can tag part of a list with `&mut items[1..]`.

The common mistake is `*item = format!("{item} ({room})")`. That is in place as far as the list goes, but it still makes a new text buffer per item and drops the old one.

<!-- stage: stretch3 -->
Clippy does a lot of the finding here. Before any changes it reports four kinds of problem in this section, and each is a small lesson.

`clone_on_copy`: `packed.1.clone()`. A `u32` lives entirely on the stack, with no heap buffer behind it, so duplicating it is a plain copy of four bytes, and Rust does that for you whenever you use one. That is what being a `Copy` type means. Calling `.clone()` on a `Copy` type isn't slow, it's noise, and it hides the clones that matter.

`ptr_arg`: `&Vec<(String, u32)>` and `&String` parameters. As in the core stage, the slice forms accept more callers and lose nothing.

`needless_borrow`: `total_weight(&boxes)` when `boxes` is already a reference.

`to_string_in_format_args`: `top.to_string()` allocated a `String` only for `format!` to read it and throw it away.

Clippy's default lints miss the rest. `packed.0.clone() == label.clone()` allocated two strings per box just to compare them, and comparing never needs ownership: `==` works between a `String` and a `&str` directly. And `heaviest` cloned a label every time it found a heavier box, then returned an owned `String`. The label it wants is already in `boxes`, so it can return a reference to it:

```rust
pub fn total_weight(boxes: &[(String, u32)]) -> u32 {
    let mut total = 0;
    for packed in boxes {
        total += packed.1;
    }
    total
}

pub fn heaviest(boxes: &[(String, u32)]) -> &str {
    let mut label = "";
    let mut most = 0;
    for packed in boxes {
        if packed.1 > most {
            most = packed.1;
            label = &packed.0;
        }
    }
    label
}

pub fn is_packed(boxes: &[(String, u32)], label: &str) -> bool {
    for packed in boxes {
        if packed.0 == label {
            return true;
        }
    }
    false
}

pub fn load_sheet(boxes: &[(String, u32)]) -> String {
    let count = boxes.len();
    let kilos = total_weight(boxes);
    let top = heaviest(boxes);
    format!("{count} boxes, {kilos} kg, heaviest: {top}")
}
```

In `heaviest`, `label` is a `&str` that starts out pointing at the empty literal and is re-pointed at a box's label as the loop goes. Reassigning a reference copies a pointer and a length, never the text. With one reference going in and one coming out, Rust works out for itself that the result borrows from `boxes`, so the caller can't change or drop the boxes while still holding the label.

Returning `&str` isn't always the answer: `load_sheet` returns a `String` because its text is new. The rule from the whole challenge is the same each time. Borrow to look, borrow mutably to change, move to hand over, and clone only when you truly need two independent copies.
