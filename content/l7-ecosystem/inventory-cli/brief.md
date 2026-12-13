The warehouse team tracks stock with `inventory`, a small command-line tool: a library crate (`model`, `store`, `cli`, `error`) with a thin `main.rs` on top. It works, it has tests, and it isn't yours. Your job is to add features so that nobody reading the result can tell where the original authors stopped and you started.

Most of its shape is familiar from this level: modules declared in `src/lib.rs`, with a `pub use` for the error type (Print shop); a library that never touches the process's arguments or environment, because `main` passes them in (Tide gauge); one `thiserror` enum for every failure (Bank import); and its crates listed in `Cargo.toml` (Rota). Two things are new. `Cargo.toml`'s `[lib]` section names the library `inventory`, not `l7_inventory_cli`, so code outside it writes `use inventory::cli;`. And the inventory file is read and written by `serde`, which stretch 1 introduces.

Before writing anything, open `src/lib.rs`, or `cargo doc --open`, and follow one existing command (`receive` is a good one) from the arguments to the saved file. Try it too: `cargo run -- add bolt-m8 Bolt 40 12` then `cargo run -- list`.

The last stage holds the whole crate, tests included, to `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`, so it's worth running both as you go, as the crate's authors would.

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

Until the new variant and method exist the tests stop with **E0599** "no variant named `Ship` found for enum `inventory::cli::Command`" and **E0599** "no method named `ship` found for struct `Inventory` in the current scope". Once the variant is in the enum, the library itself stops compiling with **E0004** "non-exhaustive patterns: `cli::Command::Ship { .. }` not covered", at the `match` in `cli::run`.

<!-- stage: stretch1 -->
Buyers want to know when to reorder. Give every item a reorder level, stored in the same JSON file. There are inventory files out in the warehouse already, written before this field existed, and they must still load. `tests/fixtures/inventory-v1.json` is one of them.

The file is read and written with `serde`, the crate most Rust programs use to turn their data into a format and back, and `serde_json`, its JSON format, which `store` calls with `serde_json::from_str` and `serde_json::to_string_pretty`. `#[derive(Serialize, Deserialize)]` on `Item` writes the code that does it: each field is a key of the same name, and reading needs every field's key to be there, unless the field is an `Option`. A key the struct has no field for is skipped. A `#[serde(...)]` attribute on a field changes that field's rules. Here's the shape on a booking:

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Booking {
    guest: String,
    #[serde(rename = "party")]      // the key in the file is "party", not "size"
    size: u32,
}
```

The field attributes are listed on serde.rs, which the Library links to as "Attributes".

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

Then add a unit test to `src/model.rs`, beside the crate's own, that reads one item written the old way, with no `reorder_level` key, and checks that its level is `0`. `serde_json::from_str` reads JSON text into any type that derives `Deserialize`, and the type to make comes from the annotation:

```rust
let booking: Booking = serde_json::from_str(r#"{"guest": "Ada", "party": 4}"#)?;
```

A raw string, `r#"..."#`, saves escaping the quotes. This stage has two more checks: the library's unit tests (`cargo test --lib`) must pass, and `src/model.rs` must call `serde_json::from_str`, comments aside.

One test reads the saved file back as plain JSON, the way another program would, into a `serde_json::Value`: any JSON at all, indexed by key or position, as in `saved["items"][0]["reorder_level"]`.

Until the new items exist the tests stop with **E0609** "no field `reorder_level` on type `Item`" (and "on type `&Item`" where they hold a reference), **E0599** "no method named `set_reorder_level` found for struct `Inventory` in the current scope" (and `low_stock`), **E0599** "no variant named `Reorder` found for enum `inventory::cli::Command`", and **E0599** "no variant, associated function, or constant named `LowStock` found for enum `inventory::cli::Command` in the current scope". On the way you will meet **E0063** "missing field `reorder_level` in initializer of `Item`", in `Item::new`, and then, until the old file loads, a panic in the tests that read it: `store::load` returns `InventoryError::Format`, and its `source` is serde_json's error, "missing field `reorder_level`", with the line and column where the first item ends.

<!-- stage: stretch2 -->
Someone shipped 50 bolts when there were 40 on the shelf. Make that an error which tells them exactly what went wrong.

A new variant in `error`:

```rust
InventoryError::InsufficientStock { sku: String, requested: u32, available: u32 }
```

- Its message is `cannot ship 50 x bolt-m8: only 40 in stock`, or `cannot ship 3 x bolt-m8: none in stock` when there are none.
- `Inventory::ship` returns it when `quantity` is more than the item has, and leaves the quantity untouched. Shipping exactly everything is fine and leaves `0`.
- An unknown SKU is still `UnknownSku`, however many were asked for.
- When the `ship` command fails this way the inventory file must not be rewritten.

Named fields in an `#[error("...")]` message are as in Bank import. The two endings need more than a field: `thiserror` takes further arguments after the message, as `format!` does, and in them `.available` is the variant's field, as a reference. The crate's own `Io` variant already does this with `.path.display()`.

Until the variant exists the tests stop with **E0599** "no variant named `InsufficientStock` found for enum `InventoryError`".

<!-- stage: stretch3 -->
The tool always uses `inventory.json` in the current directory, which is no good for the van, which has its own stock. Let the user choose the file with a `--file` flag or an `INVENTORY_FILE` environment variable.

In `store`:

```rust
pub const FILE_ENV_VAR: &str = "INVENTORY_FILE";

pub fn resolve_path(flag: Option<PathBuf>, env_value: Option<OsString>) -> PathBuf
```

- The flag wins. Otherwise the environment value is used, unless it is empty. Otherwise `DEFAULT_FILE`.
- As in Tide gauge, the library doesn't read the environment: `resolve_path` is given the variable's value, and `main` reads it. Here `main` knows which variable to read, so it passes the value rather than a lookup. The value is an `OsString`, the form `std::env::var_os` returns: unlike `env::var`, it doesn't fail on a value that isn't valid Unicode.
- Give `resolve_path` a doc comment with a runnable example, a *doc test*, showing the precedence. A fenced code block in a `///` comment is compiled and run by `cargo test` as if it were a program using the crate from outside, so it names the crate in its `use` lines. `cargo test --doc` runs only those. The shape, on another crate:

  ```rust
  /// Rounds pence to the nearest ten.
  ///
  /// ```
  /// use till::round_ten;
  /// assert_eq!(round_ten(1234), 1230);
  /// ```
  pub fn round_ten(pence: u64) -> u64
  ```

  This stage has a doc test check: `cargo test --doc` must pass, with at least one doc test.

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
- `--file <path>` with no command after it is what `parse` says about no command: `InventoryError::Usage` with the whole of `cli::USAGE`.

Finally, wire it into `src/main.rs`: call `parse_invocation`, read the variable with `std::env::var_os(store::FILE_ENV_VAR)`, resolve the path and run. Mention the flag, `--file`, and the variable, `INVENTORY_FILE`, in `cli::USAGE`.

```text
$ INVENTORY_FILE=van.json inventory list
$ inventory --file shop.json ship bolt-m8 3
```

This is the last stage, so it also asks that nobody can tell your code from the authors' by its formatting or its lints. As in Weather station, in Level 1, the whole crate, `src/` and `tests/` alike, must pass `cargo fmt --check` and be clean under `cargo clippy --all-targets -- -D warnings`.

Until the new items exist the tests stop with **E0425** "cannot find function `resolve_path` in module `store`", "cannot find function `parse_invocation` in module `cli`" and "cannot find value `FILE_ENV_VAR` in module `store`".
