<!-- stage: core -->
The signatures already say who owns what, so the bodies are short. For each one, look at the parameter types and ask what they allow you to do: read only, change in place, or do anything at all. In `mark_fragile` the parcel is yours, so you don't need to make a new `String`.

---

`for parcel in shelf` visits each label on a borrowed shelf, and a `String` can be compared with a `&str` using `==`. `shelf.push(parcel)` moves the parcel onto the end of the `Vec`. `push_str` adds text to the end of a `String`, and `ends_with` tells you what it already ends with. A parameter you own can be made changeable by writing `mut` in front of its name.

---

`is_waiting`: loop over the shelf, `return true` as soon as `parcel == label`, and finish with `false` after the loop. `check_in`: `shelf.push(parcel);` and then `shelf.len()` as the last line; you can't mention `parcel` after the push, because it has moved. `mark_fragile`: change the signature's parameter to `mut parcel: String`, then `if !parcel.ends_with(" [FRAGILE]") { parcel.push_str(" [FRAGILE]"); }` and return `parcel`.

<!-- stage: stretch1 -->
Go through the parameters one at a time, six in all. For each one: does the function only read it, change it in place, or need to keep it (or use it up)? And does the brief say the caller still wants it afterwards? Those two answers pick between `&`, `&mut` and by value every time.

---

Read-only text is best taken as `&str`: it accepts a literal such as `"Asha"` and also `&name` when `name` is a `String`. A read-only shelf is `&[String]`. A shelf whose labels are changed in place needs `&mut`. A value that will be stored somewhere, like the new label, should arrive by value so it can be moved into place with no copy. And the only way to make a value unusable for the caller afterwards is to take it by value.

---

`count_for(shelf: &[String], name: &str)`: loop and count the labels where `parcel.starts_with(name)`. `relabel(shelf: &mut [String], old: &str, new: String)` (`&mut Vec<String>` works too): loop with `for parcel in shelf.iter_mut()`, and when `*parcel == old`, do `*parcel = new;` and `return true;` straight away; `false` after the loop. `dispatch(van: Vec<String>)`: start with `let mut manifest = format!("Dispatched {}", van.len());`, then `for parcel in van` and add a space, `[`, the label and `]` to the manifest for each one.

<!-- stage: stretch2 -->
Both functions change what they are given and the caller keeps using it, which settles the borrow-or-own question quickly. The harder part is inside: you hold a `&mut Vec<String>`, and you need to get a whole `String` out of it. Indexing only lets you look. Which `Vec` methods actually take an element out and give it to you?

---

`shelf.remove(i)` takes the element at position `i` out of the `Vec`, closes the gap, and returns the element as an owned `String`. `pop()` does the same for the last element, and `append` moves everything from one `Vec` onto the end of another, leaving the first one empty. After a `remove(i)`, the next parcel has slid down into position `i`, so think carefully about when to move on to `i + 1`.

---

`unload(van: &mut Vec<String>, shelf: &mut Vec<String>)`: note `van.len()` first, then `shelf.append(van);` and return the count. (A loop of `shelf.push(van.remove(0))` while the van isn't empty also works.) `collect_for(shelf: &mut Vec<String>, name: &str)`: make an empty `collected`, and walk the shelf with `let mut i = 0; while i < shelf.len() { ... }`. Inside, if `shelf[i].starts_with(name)` then `collected.push(shelf.remove(i));` and do *not* add to `i`; otherwise `i += 1`. Return `collected`.

<!-- stage: stretch3 -->
The return types are references, so each function must be returning part of something it was lent; a function can't return a reference to something it created itself. That already tells you the parameters are borrows. The remaining question is which borrowed type: look at the different things the tests pass in and find the one type that all of them can become.

---

`&str` accepts a string literal and also `&label` where `label` is a `String`. `&[String]` accepts `&shelf` for a `Vec`, `&shelf[1..]` for part of one, and a reference to an array. To cut a piece out of a borrowed value you slice it: `&label[..n]` is the first `n` bytes of a label and `&shelf[n..]` is the shelf from position `n` on. `label.find(':')` gives `Some(position)` or `None`, and so does `shelf.first()` with the first parcel.

---

`recipient(label: &str) -> &str`: `match label.find(':')` with `Some(colon) => &label[..colon]` and `None => label`. `oldest(shelf: &[String]) -> &str`: `match shelf.first()` with `Some(label) => label` and `None => ""`. `overflow(shelf: &[String], capacity: usize) -> &[String]`: slicing with `&shelf[capacity..]` panics if `capacity` is past the end, so check `shelf.len() > capacity` first and return `&[]` in the `else` branch.
