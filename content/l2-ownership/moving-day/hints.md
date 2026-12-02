<!-- stage: core -->
For each parameter, ask what the function does with it: keep it, change it, or just look at it. Every parameter in this section is only looked at.

---

A function that only reads text takes `&str`, and one that only reads a list takes a slice, `&[String]`. A caller with a `Vec<String>` passes `&items`, and a caller with a `String` passes `&room`; a string literal like `"glasses"` is a `&str` already. Inside the function a slice has `.len()`, can be looped over with `for`, and has `.join(", ")`, just like a `Vec`.

---

Paste the four signatures from the brief over the old ones. `count_items`, `has_item` and `box_label` then compile with their bodies untouched. In `manifest`, the three arguments are now references, so pass them straight on: `box_label(room, number)`, `count_items(items)` and `has_item(items, "glasses")`, with no `.clone()`, no `&` and no `String::from`.

<!-- stage: stretch1 -->
In each function, find the moment when two copies of the same text exist at once. One of them is about to be thrown away. Which one, and did you need to make the other?

---

Passing an owned `String` to `push` moves it into the `Vec`: three numbers are copied and the text stays put. A `Vec` gives values back the same way. `remove(position)` doesn't just delete, it returns the `String` it took out, and `append` moves every element from one `Vec` to the end of another.

---

`load`: push `item` itself, since the function owns it and has no other use for it. `unload`: the whole body can be `van.remove(position)`, because `remove` returns the item. `transfer`: `to.append(from)` does the job in one call and leaves `from` empty; a loop that pushes `from.remove(0)` onto `to` until `from` is empty works too.

<!-- stage: stretch2 -->
Each of these functions is given a value, makes a new one that is nearly the same, and drops the original. What would the body look like if it could simply change the original?

---

A `&mut String` lets you call `push_str` and `push` on the caller's string, and a `&mut Vec<String>` lets you call `remove` on the caller's list. A `for` loop over a `&mut [String]` gives you each item as a `&mut String`. To remove from a `Vec` while you walk through it, a `for` loop won't do, because it borrows the list for the whole loop. Use a `while` loop and an index.

---

`mark_fragile`: one `push_str` on `label`, and no return value. `remove_item`: `let mut i = 0; while i < items.len() { ... }`; when `items[i] == name`, call `items.remove(i)`, add one to your count and leave `i` alone, because the next item has just slid into position `i`; otherwise add one to `i`. `tag_all`: `for item in items { ... }` with `item.push_str(" (")`, `item.push_str(room)` and `item.push(')')`. Assigning `*item = format!(...)` makes a new buffer, which is what the address test catches.

<!-- stage: stretch3 -->
Run `cargo clippy --all-targets` first and take its warnings one at a time. Each one names the lint and suggests a replacement. Then look for the copies it doesn't mention.

---

`u32` is a `Copy` type: using `packed.1` gives you the number, and `.clone()` adds nothing. A `String` can be compared with a `&str` using `==` with no conversion on either side, and `format!` can print a `&str` directly. To return text that already lives in the input, return a `&str` that points at it: `&packed.0` is a `&String`, which Rust accepts wherever a `&str` is wanted.

---

Change the four signatures first. In `total_weight` and `heaviest`, use `packed.1` with no `.clone()`. In `heaviest`, start with `let mut label = "";`, assign `label = &packed.0;` in the loop and return `label`. In `is_packed`, compare with `packed.0 == label`. In `load_sheet`, `boxes` is already a reference, so call `total_weight(boxes)` and `heaviest(boxes)` with no `&`, and put `top` into the `format!` as it is.
