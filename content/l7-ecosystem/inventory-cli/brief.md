The warehouse team tracks stock with `inventory`, a small command-line tool: a library crate (`model`, `store`, `cli`, `error`) with a thin `main.rs` on top. It works, it has tests, and it isn't yours. (In code the library is called `inventory`, as in `use inventory::cli;`.) Your job is to add features so that nobody reading the result can tell where the original authors stopped and you started. Before writing anything, read `src/lib.rs` and follow one existing command (`receive` is a good one) from the arguments to the saved file. Try it too: `cargo run -- add bolt-m8 Bolt 40 12` then `cargo run -- list`.

<!-- stage: core -->
Stock can be booked in with `receive`, but there is no way to book it out. Add a `ship` command, end to end.

In `cli`:

```rust
// a new variant of cli::Command
Ship { sku: String, quantity: u32 }
```

- `inventory ship <sku> <quantity>` parses to `Command::Ship`.
- Wrong arguments give the same kind of errors as the other commands: `usage: inventory ship <sku> <quantity>` for the wrong number of arguments, and ``quantity must be a whole number, got `some` `` for a bad number.
- Add a line for `ship <sku> <quantity>` to the `cli::USAGE` text.
- Running it takes the stock out, saves the file and returns `shipped 3 x bolt-m8 (37 in stock)`.

In `model`:

```rust
impl Inventory {
    /// Books stock out. Returns the quantity left.
    pub fn ship(&mut self, sku: &str, quantity: u32) -> Result<u32>
}
```

- An unknown SKU is `InventoryError::UnknownSku`, as it is for `receive`.
- Shipping more than is in stock gets a proper answer in stretch 2. For now, just make sure it can't panic.

```text
$ inventory ship bolt-m8 3
shipped 3 x bolt-m8 (37 in stock)
```

The crate has its own unit tests in each module (`cargo test --lib`). Keep them passing, and add to them as the existing code does.

<!-- stage: stretch1 -->
Buyers want to know when to reorder. Give every item a reorder level, stored in the same JSON file. There are inventory files out in the warehouse already, written before this field existed, and they must still load. `tests/fixtures/inventory-v1.json` is one of them.

In `model`:

```rust
// a new public field on Item
pub reorder_level: u32

impl Inventory {
    pub fn set_reorder_level(&mut self, sku: &str, level: u32) -> Result<()>
    pub fn low_stock(&self) -> Vec<&Item>
}
```

- `Item::new` keeps its four arguments; new items start with a level of `0`, which means "no level set".
- An old file with no `reorder_level` loads with every level at `0`. Saving writes the field out.
- `set_reorder_level` fails with `UnknownSku` for a SKU that isn't there.
- `low_stock` returns the items that have a level above `0` and a quantity at or below it, in SKU order.

In `cli`, two more `Command` variants:

```rust
Reorder { sku: String, level: u32 }   // inventory reorder <sku> <level>
LowStock                              // inventory low-stock
```

- `reorder bolt-m8 50` saves the level and returns `reorder level for bolt-m8 set to 50`.
- `low-stock` changes nothing and returns one line per low item, `bolt-m8: 40 in stock (reorder at 50)`, joined with `\n`, or `nothing to reorder` when there are none.

<!-- stage: stretch2 -->
Someone shipped 50 bolts when there were 40 on the shelf. Make that an error which tells them exactly what went wrong.

A new variant in `error`:

```rust
InventoryError::InsufficientStock { sku: String, requested: u32, available: u32 }
```

- Its message is `cannot ship 50 x bolt-m8: only 40 in stock`.
- `Inventory::ship` returns it when `quantity` is more than the item has, and leaves the quantity untouched. Shipping exactly everything is fine and leaves `0`.
- An unknown SKU is still `UnknownSku`, however many were asked for.
- When the `ship` command fails this way the inventory file must not be rewritten.

<!-- stage: stretch3 -->
The tool always uses `inventory.json` in the current directory, which is no good for the van, which has its own stock. Let the user choose the file with a `--file` flag or an `INVENTORY_FILE` environment variable.

In `store`:

```rust
pub const FILE_ENV_VAR: &str = "INVENTORY_FILE";

pub fn resolve_path(flag: Option<PathBuf>, env_value: Option<OsString>) -> PathBuf
```

- The flag wins. Otherwise the environment value is used, unless it is empty. Otherwise `DEFAULT_FILE`.
- The function takes the variable's *value* as an argument and does not read the environment itself: that keeps it testable. Reading the variable is `main`'s job.
- Give `resolve_path` a doc comment with a runnable example (a doc test) showing the precedence. `cargo test --doc` runs it.

In `cli`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub file: Option<PathBuf>,
    pub command: Command,
}

pub fn parse_invocation(args: &[String]) -> Result<Invocation>
```

- `--file <path>` is only recognised as the first argument; everything after it is parsed by the existing `parse`. So `--file stock.json receive bolt-m8 5` gives `file: Some("stock.json")` and a `Receive` command.
- No flag gives `file: None`.
- `--file` with nothing after it is `InventoryError::Usage` with the message `--file needs a path`.

Finally, wire it into `src/main.rs`: call `parse_invocation`, read the variable with `std::env::var_os(store::FILE_ENV_VAR)`, resolve the path and run. Mention the flag and the variable in `cli::USAGE`.

```text
$ INVENTORY_FILE=van.json inventory list
$ inventory --file shop.json ship bolt-m8 3
```
