<!-- stage: core -->
Once the pricing code is in a file of its own, it's a module of its own, and both sides of the move lose sight of something. What does the pricing code mention that it no longer has, and what does the code left in `src/lib.rs` call that it can no longer see?

---

`mod pricing;` in `src/lib.rs` reads `src/pricing.rs`, and `pub` on that line lets the tests in. Each file brings in what it uses from elsewhere with its own `use` lines: `crate::` for something from the crate root, `std::` for the standard library. An item without `pub` is private to the module it's in.

---

Three places change. The top of `src/lib.rs` gains the module's declaration and a `use` line for the pricing items the basket code still calls. The top of `src/pricing.rs` gains a `use` line for each of the two names it used to get from `lib.rs`. And of the functions you moved, only the one the basket also calls needs `pub` in front of it.

<!-- stage: stretch1 -->
Draw the tree before you move anything: which module is inside which, and which are siblings? Each piece of the order code has to find its neighbours from where it now sits.

---

`super::` starts a path at the parent module, and `crate::` at the root. A child can use its parent's private items with no `pub` added, but a parent can't see into its children, nor one sibling into another, without `pub`. `mod line;` in `src/orders.rs` reads `src/orders/line.rs`.

---

The work is in the `use` lines at the top of each new file, and of `src/lib.rs`, whose imports change to suit what's left in it; `src/orders.rs` also declares its two children. The busiest file is `basket.rs`: what it needs from its sibling `line` and from its parent is reachable through `super`, and what it needs from pricing is what `lib.rs` imported in core, reachable from the root.

<!-- stage: stretch2 -->
Look down the list of items in `cargo doc --open`. Is anything there that the shop's website has no use for, public only because another module needed it? And what stops a caller from building a `Job` the press can't run?

---

`pub(crate)` makes an item visible anywhere in this crate and nowhere outside it. A struct with private fields can only be built with a struct literal inside its own module, so a constructor in that module becomes the only way in for everyone else, and the rule lives in one place.

---

In `src/pricing.rs`, the item to narrow is the one you made `pub` in core so that the basket could call it. In `src/orders/line.rs`, `Job` loses its two `pub`s and gains an `impl` block with `new` and the two getters; the two checks on the number of copies move out of `parse_line` into `new`, and `parse_line` hands its product and copies to `new` at the end. Then `basket.rs` reads each job through the getters.

<!-- stage: stretch3 -->
Callers want the short names back, and the code should stay where it is. Can a module offer a name for an item that lives in another module?

---

`pub use path::Item;` makes `Item` part of the module's public face, another path to the same item. A plain `use` brings a name in for the module's own code only, which is why the tests say `Basket` is private when `src/lib.rs` plainly has it.

---

It all happens at the top of `src/lib.rs`, and no other file changes. The `use` lines that `quote_order` relies on become public, and the rest of the starter's names join them, each imported from the module it lives in now.
