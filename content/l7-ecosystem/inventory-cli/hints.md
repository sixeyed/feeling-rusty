<!-- stage: core -->
You don't need to design anything: `receive` already does almost exactly this in the other direction. Find every place `Receive` or `receive` appears in `src/` and you have your to-do list.

---

There are four places: the `Command` enum, a pair of arms in `cli::parse` (the exact shape, then the catch-all that produces the usage error), an arm in `cli::run`, and a method on `Inventory` in `model.rs`. The helpers `usage(..)`, `number(..)` and `Inventory::get_mut` already produce the error messages the tests expect.

---

In `model.rs`, write `ship` next to `receive`: `let item = self.get_mut(sku)?;` then take the quantity away with `saturating_sub` so it can't underflow, and return `item.quantity`. In `cli::parse`, copy the two `"receive"` arms and change the word and the variant. In `cli::run`, add a `Command::Ship { sku, quantity }` arm that calls `inventory.ship` and formats `shipped {quantity} x {sku} ({in_stock} in stock)`; because it sits in the `match` with the other changing commands, the save after the `match` happens for free. Then add the line to `USAGE`.

<!-- stage: stretch1 -->
The interesting question is what serde should do when the JSON has no `reorder_level` key. Run the stretch tests after adding only the field and read the error from the old-format fixture.

---

`#[serde(default)]` on a field tells serde to use `Default::default()` when the key is missing; for `u32` that is `0`. Everything else in this stage follows patterns already in the crate: `set_reorder_level` is a one-field change through `get_mut`, and `low-stock` is a read-only command like `list`.

---

In `model.rs`, add `#[serde(default)] pub reorder_level: u32` to `Item` and `reorder_level: 0` in `Item::new`. `low_stock` is `self.items.iter().filter(|item| item.reorder_level > 0 && item.quantity <= item.reorder_level).collect()`. In `cli.rs`, add the variants, a pair of parse arms for each (`["low-stock"]` and `["low-stock", ..]`, like `list`), and in `run` make `LowStock` return early beside `List` so nothing is saved. A `render_low_stock` function next to `render_list` keeps `run` tidy.

<!-- stage: stretch2 -->
An error is only useful if the person reading it can act on it. What three facts does someone need when a shipment is refused? And where is the one place that knows all three?

---

With `thiserror`, a variant with named fields gets its message from `#[error("... {field} ...")]`, with the fields interpolated by name. `u32::checked_sub` returns `None` on underflow, which is a tidy way to detect "more than we have" without changing anything.

---

Add `InsufficientStock { sku: String, requested: u32, available: u32 }` to `InventoryError` with `#[error("cannot ship {requested} x {sku}: only {available} in stock")]`. In `Inventory::ship`, after `get_mut(sku)?` (so unknown SKUs are still reported first), replace the saturating subtraction with `item.quantity.checked_sub(quantity).ok_or_else(|| InventoryError::InsufficientStock { .. })?`. You shouldn't need to touch `cli::run`: look at where its `?` sits relative to `store::save`.

<!-- stage: stretch3 -->
There are three sources for one setting. Separate deciding (a pure function of three inputs) from gathering (reading args and the environment). Which module does each belong in?

---

`Option::or_else` and `unwrap_or_else` chain fallbacks neatly. `OsString::is_empty` and `PathBuf::from(os_string)` cover the environment value. For the flag, slice patterns work on `&[String]` too: `[flag, path, rest @ ..] if flag == "--file"`. A doc test is a fenced code block inside a `///` comment; it is compiled as a separate crate, so it must `use inventory::store::resolve_path;`.

---

In `store.rs`: `flag.or_else(|| env_value.filter(|v| !v.is_empty()).map(PathBuf::from)).unwrap_or_else(|| PathBuf::from(DEFAULT_FILE))`, with a `///` comment containing a fenced example that asserts each of the three cases. In `cli.rs`: match `args` for the `--file` shapes to get `(file, rest)`, return the `Usage("--file needs a path")` error for a lone `--file`, and finish with `Ok(Invocation { file, command: parse(rest)? })`. In `main.rs`, replace `cli::parse(&args)` with `cli::parse_invocation(&args)` and compute the path inside the `and_then` closure.
