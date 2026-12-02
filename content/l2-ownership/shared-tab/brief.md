A group of friends keeps a shared tab on a night out: a `Vec<(String, u32)>` of `(name, pence owed)` pairs, in the order people joined. The code that manages it was written in a hurry. Whenever the borrow checker objected, the author added a `.clone()` and moved on, so it all compiles, and a good deal of it quietly does nothing: it updates a copy of the tab, throws the copy away, and the real tab never changes. Your job is to find those places and fix them. The tests are right; the code is wrong.

One rule for the whole challenge: another `.clone()` is never the fix. Each function can do its job by borrowing the caller's tab with `&mut` and changing it in place.

<!-- stage: core -->
`src/lib.rs` has four functions. `total` and `owed_by` only read the tab and are fine. `join` and `leave` are supposed to change it, and the doc comment above each one says how. Run the tests and compare what the tab should look like (`right`) with what it does look like (`left`).

When you've fixed them, the two functions must have these signatures:

```rust
pub fn join(tab: &mut Vec<(String, u32)>, name: &str) -> bool
pub fn leave(tab: &mut Vec<(String, u32)>, name: &str) -> u32
```

That isn't what they have now, so start by asking why the code compiled at all, and what the author had to do to make it.

```rust
let mut tab = vec![(String::from("Asha"), 450)];

join(&mut tab, "Ben");     // true; the tab is now Asha 450, Ben 0
join(&mut tab, "Ben");     // false; nothing changes
leave(&mut tab, "Asha");   // 450; only Ben is left on the tab
leave(&mut tab, "Dee");    // 0; nothing changes
```

A couple of tests pass already. They cover the cases where the tab isn't meant to change, and they should keep passing.

<!-- stage: stretch1 -->
The code for ordering is in `src/stretch1.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`, near the top:

```rust
pub mod stretch1;
```

It compiles, so your core tests keep passing, but look at what the compiler prints while it builds: there are two warnings, and they are worth reading.

Both functions already have the right signatures, so leave those alone:

```rust
pub fn add_order(tab: &mut Vec<(String, u32)>, name: &str, price: u32)
pub fn split_round(tab: &mut [(String, u32)], price: u32)
```

This time the tab really is borrowed with `&mut`, and the changes still go missing. Both functions walk through the tab with a `for` loop, so look hard at what each loop is walking through and what its loop variable is. (`to_vec()` on a slice does what `clone()` does on a `Vec`: it makes a new `Vec` with a copy of every element.)

```rust
// tab: Asha 450, Ben 300
add_order(&mut tab, "Ben", 525);   // Asha 450, Ben 825
add_order(&mut tab, "Cal", 600);   // Asha 450, Ben 825, Cal 600

// tab: Asha 0, Ben 0, Cal 0
split_round(&mut tab, 1000);       // Asha 334, Ben 333, Cal 333
```

The way to change the elements of a collection as you loop over them is `for entry in tab.iter_mut()`. Each `entry` is then a `&mut (String, u32)` pointing into the tab itself, and `entry.1 += 5` changes the real thing.

<!-- stage: stretch2 -->
Add `pub mod stretch2;` to `lib.rs`. This module handles money coming in:

```rust
pub fn pay(tab: &mut [(String, u32)], name: &str, amount: u32) -> u32
pub fn cover(tab: &mut [(String, u32)], payer: &str, friend: &str) -> bool
```

The signatures are right and so is the private helper `position`, which finds where someone is on the tab. No loops are involved this time: each function finds the entry it wants by index and then goes wrong with what it does next.

`pay` takes `amount` off what `name` owes and returns their change. `cover` moves everything `friend` owes onto `payer`. The doc comments have the details.

```rust
// tab: Asha 450, Ben 300, Cal 725
pay(&mut tab, "Asha", 200);      // 0 change; Asha now owes 250
pay(&mut tab, "Ben", 500);       // 200 change; Ben now owes 0
pay(&mut tab, "Dee", 1000);      // 1000: Dee isn't on the tab and gets it all back

// tab: Asha 450, Ben 300, Cal 725
cover(&mut tab, "Cal", "Asha");  // true; Asha 0, Ben 300, Cal 1175
cover(&mut tab, "Cal", "Dee");   // false; nothing changes
cover(&mut tab, "Ben", "Ben");   // true; nothing changes
```

`cover` is the interesting one. Rust won't give you `&mut` references to two elements of the same slice at once, which is very likely why the clones are there. You don't need two references. Think about what kind of value an amount is, and whether you need a reference to it at all.

<!-- stage: stretch3 -->
Add `pub mod stretch3;` to `lib.rs`. This is the end of the night:

```rust
pub fn settled_names(tab: &[(String, u32)]) -> Vec<String>
pub fn close(tab: &mut Vec<(String, u32)>, tip_percent: u32) -> u32
```

`close` takes everyone who owes nothing off the tab, adds the tip to what everyone else owes, and returns the total now due. It does the work with two private helper functions, and neither helper has any effect. Fix that by changing the helpers' signatures, which are yours to redesign, and the way `close` calls them. Keep the two public signatures as they are.

```rust
// tab: Asha 2000, Ben 0, Cal 1050, Dee 0
settled_names(&tab);    // ["Ben", "Dee"]
close(&mut tab, 10);    // 3355; the tab is now Asha 2200, Cal 1155
```

There are six `.clone()` calls in this file and they are not all the same. Some are the bug. Some are harmless noise, copying a value that would have been copied anyway. One is doing a real job and has to stay. To help you sort them, this stage is also checked with clippy, across the whole crate: `cargo clippy --all-targets -- -D warnings` must be clean. Clippy knows nothing about your bug, but it does spot a pointless clone, and it has opinions about parameter types too, so it may ask for small changes to code you wrote in earlier stages.
