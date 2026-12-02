A removals company keeps its paperwork in a small library: a packing list is a `Vec<String>` of item names, a box label is a `String` like `Kitchen #3`, and the van is a `Vec<String>` of whatever has been loaded. The code in `src/lib.rs` compiles and gives the right answers. It is also wasteful from top to bottom: text and whole lists are copied when all anyone wanted was a look. Your job is to refactor it so that nothing is copied without need, while every function keeps doing exactly what it does now.

There is nothing new to build. Each stage covers one section of `src/lib.rs`, and each stage's tests pin down the better version by the way they call the functions and by checking where the data sits in memory.

<!-- stage: core -->
The four functions in the first section only read what they are given, but they take `String` and `Vec<String>` by value, so every caller has to give its data away or clone it first. `manifest` shows the cost: it clones the whole list twice just to count it and search it.

**The tests for this stage will not compile until the signatures change**, so expect a screen of "mismatched types" errors the first time you run them. That is the tests calling the functions the new way. Change these four functions to borrow:

```rust
pub fn count_items(items: &[String]) -> usize
pub fn has_item(items: &[String], name: &str) -> bool
pub fn box_label(room: &str, number: u32) -> String
pub fn manifest(room: &str, number: u32, items: &[String]) -> String
```

Then tidy the bodies: when you are done there should be no `.clone()` and no `String::from` left in this section. The results must not change.

```rust
let items = vec![String::from("kettle"), String::from("mugs")];

count_items(&items)               // 2
count_items(&items[..1])          // 1: a slice can be part of a list
has_item(&items, "mugs")          // true
box_label("Kitchen", 3)           // "Kitchen #3"
manifest("Kitchen", 3, &items)    // "Kitchen #3 (2): kettle, mugs"
// `items` is still yours, to use again
```

A box with `glasses` in it still gets ` - handle with care` on the end of its manifest line.

Leave the other sections of the file alone for now.

<!-- stage: stretch1 -->
The second section loads and unloads the van. These signatures are already right, and **this stage's tests compile straight away**; some of them fail when you run them.

```rust
pub fn load(van: &mut Vec<String>, item: String)
pub fn unload(van: &mut Vec<String>, position: usize) -> String
pub fn transfer(from: &mut Vec<String>, to: &mut Vec<String>)
```

`load` takes its `item` by value, and that is the right choice: the van is going to keep it. The waste is inside the bodies. Each function is handed a `String` it owns, or has one sitting in a `Vec` it is allowed to change, and it makes a second copy of the text anyway.

A `String` is two things. On the stack there are three numbers: a pointer, a length and a capacity. On the heap there is the buffer of text that the pointer leads to. Moving a `String` copies the three numbers and leaves the buffer exactly where it is. Cloning a `String` asks for a new buffer and copies all the text across.

The tests can tell the difference. `as_ptr()` gives the address of a `String`'s heap buffer, and the tests check that the address is the same before and after:

```rust
let item = String::from("grandfather clock");
let text_address = item.as_ptr();

load(&mut van, item);
let back_again = unload(&mut van, 0);

back_again.as_ptr() == text_address   // must be true: same buffer, never copied
```

Change the three bodies so that every item is moved and none is cloned. Keep the signatures and the behaviour: `load` adds at the back, `unload` removes the item at `position` and returns it, `transfer` puts everything from `from` on the back of `to` in the same order and leaves `from` empty.

<!-- stage: stretch2 -->
The third section changes labels and lists, and it does so the long way round: each function takes ownership of a value, builds a brand new one, and hands that back. The caller has to write `label = mark_fragile(label);`, and every item on a list is copied to take one off.

When a function's job is to change something the caller owns, borrow it with `&mut` and change it where it stands.

**The tests for this stage will not compile until the signatures change.** Change these three functions:

```rust
pub fn mark_fragile(label: &mut String)
pub fn remove_item(items: &mut Vec<String>, name: &str) -> usize
pub fn tag_all(items: &mut [String], room: &str)
```

- `mark_fragile` adds ` [FRAGILE]` to the end of the caller's label.
- `remove_item` takes every item called `name` off the caller's list, keeping the rest in order. It no longer needs to return the list, so it returns something useful instead: how many items it removed.
- `tag_all` writes the room after every item it is given, so `kettle` becomes `kettle (Kitchen)`. It takes a mutable slice, because it changes the items but never adds or removes any.

```rust
let mut label = String::from("Kitchen #3");
mark_fragile(&mut label);              // label is now "Kitchen #3 [FRAGILE]"

let mut items = vec![String::from("mugs"), String::from("kettle"), String::from("mugs")];
remove_item(&mut items, "mugs");       // 2; items is now ["kettle"]
tag_all(&mut items, "Kitchen");        // items is now ["kettle (Kitchen)"]
```

The tests check addresses again. After `remove_item` the list must be in the same buffer with the same capacity, and the items left on it must still own the same text. `mark_fragile` and `tag_all` are tested with strings that have spare capacity, and the text must grow inside the buffer it already has. Building a replacement with `format!` gives the right text at the wrong address.

<!-- stage: stretch3 -->
The last section weighs the boxes. A packed box is a `(label, kilos)` pair, and every box weighs at least 1 kilo. These functions already borrow, which is a start, but they borrow clumsily and then clone almost everything they touch: numbers, labels they only compare, labels they only print.

**The tests for this stage will not compile until the signatures change.** Change all four functions:

```rust
pub fn total_weight(boxes: &[(String, u32)]) -> u32
pub fn heaviest(boxes: &[(String, u32)]) -> &str
pub fn is_packed(boxes: &[(String, u32)], label: &str) -> bool
pub fn load_sheet(boxes: &[(String, u32)]) -> String
```

Note the return type of `heaviest`. The label it returns is already inside one of the boxes, so it can hand back a borrowed `&str` that points at that text. The tests check the address.

This stage is also checked with clippy, across the whole crate: `cargo clippy --all-targets -- -D warnings` must be clean. Run it before you change anything and read what it says. It will point at `.clone()` called on a `u32`, at `&Vec` and `&String` parameters, at a `&` in front of something that is already a reference, and at a `.to_string()` inside `format!`. Clippy will not catch everything, though. It says nothing about a `String` cloned just to compare it with another, so finish by reading the section yourself: there should be no `.clone()` and no `.to_string()` left in it.

```rust
let boxes = vec![
    (String::from("Kitchen #1"), 12),
    (String::from("Loft #2"), 20),
    (String::from("Hall #1"), 9),
];

total_weight(&boxes)          // 41
heaviest(&boxes)              // "Loft #2", borrowed from `boxes`; "" if there are no boxes
is_packed(&boxes, "Hall #1")  // true
load_sheet(&boxes)            // "3 boxes, 41 kg, heaviest: Loft #2"
```

If two boxes are equally heavy, `heaviest` reports the first, as it does now.
