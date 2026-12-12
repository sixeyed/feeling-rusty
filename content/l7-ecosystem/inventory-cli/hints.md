<!-- stage: core -->
You don't need to design anything: `receive` already does almost exactly this in the other direction. Every place it appears in `src/` is a place `ship` needs too, and find all references, from Print shop, lists them.

---

There are four places: the `Command` enum, a pair of arms in `cli::parse` (the exact shape, then the catch-all that explains it), an arm in `cli::run`, and a method on `Inventory`. The crate's helpers `usage`, `number` and `Inventory::get_mut` already make the error messages the tests expect, and `saturating_sub` takes away without going below zero.

---

Add the variant first and let E0004 take you to `cli::run`: the new arm belongs in the `match` with the other commands that change stock, so the save after the `match` covers it. In `cli::parse`, the new pair of arms mirrors `receive`'s, exact shape before catch-all. In `model.rs`, `ship` sits beside `receive` and finds its item the same way, so the unknown-SKU error comes from the helper and not from new code of yours.

<!-- stage: stretch1 -->
The interesting question is what serde should do when the JSON has no `reorder_level` key. Add only the field, run the stretch tests, and read the error the old-format fixture gives.

---

serde has a field attribute for a missing key: `#[serde(default)]` fills the field with its type's `Default::default()`, which for `u32` is `0`. Everything else in this stage follows patterns already in the crate: a one-field change through `get_mut`, and a read-only command like `list`.

---

In `model.rs`, the attribute goes on the new field, and `Item::new` gives the field the value that means "no level". `low_stock` filters on the brief's two conditions; the fixture's washers, at zero with no level, are there for the one that's easy to forget. In `cli.rs`, `low-stock` gets the same pair of parse arms as `list`, and in `run` it returns early beside `List`, so nothing is saved. A render function next to `render_list` keeps `run` short.

<!-- stage: stretch2 -->
An error is only useful if the person reading it can act on it. What three facts does someone need when a shipment is refused? And where is the one place that knows all three?

---

`u32::checked_sub` returns `None` where the answer would go below zero, and changes nothing. For the two endings of the message, thiserror's extra format arguments can call a function of your own, passing it a field.

---

In `error.rs`, the variant's message ends in a `{}` filled by a small private function beside the enum that turns the available count into its words; the `Io` variant shows how to reach a field there. In `Inventory::ship`, keep `get_mut` first, so an unknown SKU is still reported as one, and turn `checked_sub`'s `None` into the new variant before anything is assigned. `cli::run` needs no change: look at where its `?` sits relative to `store::save`.

<!-- stage: stretch3 -->
There are three sources for one setting. Separate deciding (a pure function of three inputs) from gathering (reading the arguments and the environment). Which module does each belong in?

---

`Option::or_else` and `unwrap_or_else` chain fallbacks, and `Option::filter` can drop a value that is there but empty: `OsString` has `is_empty`. For the flag, a slice pattern with a guard works on `&[String]` as `parse`'s do on `&[&str]`, and `rest @ ..` names whatever comes after.

---

`resolve_path` in `store.rs` needs no `if`: the brief's precedence reads left to right as `Option` fallbacks, and its doc example makes one call for each rule. `parse_invocation` in `cli.rs` is one `match` on `args` that settles the file and the rest, with an early return for the lone flag, and then hands the rest to `parse`. In `main.rs`, the path is worked out inside the closure that runs the command, from the invocation and the variable.
