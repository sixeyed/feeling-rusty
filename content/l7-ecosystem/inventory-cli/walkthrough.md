<!-- stage: core -->
In an unfamiliar codebase, the fastest route to a new feature is to find its nearest relative and trace it. Find all references on `receive`, as in Print shop, or a search of `src/`, turns up four places, and that is the whole shape of a command in this crate: a `Command` variant, two arms in `parse`, one arm in `run`, and a method on `Inventory`. `ship` needs the same four.

```rust
// model.rs, next to `receive`
/// Books stock out. Returns the quantity left.
pub fn ship(&mut self, sku: &str, quantity: u32) -> Result<u32> {
    let item = self.get_mut(sku)?;
    item.quantity = item.quantity.saturating_sub(quantity);
    Ok(item.quantity)
}

// cli.rs: the enum
Ship {
    sku: String,
    quantity: u32,
},

// cli.rs: parse
["ship", sku, quantity] => Ok(Command::Ship {
    sku: sku.to_string(),
    quantity: number("quantity", quantity)?,
}),
["ship", ..] => Err(usage("ship <sku> <quantity>")),

// cli.rs: run
Command::Ship { sku, quantity } => {
    let in_stock = inventory.ship(&sku, quantity)?;
    format!("shipped {quantity} x {sku} ({in_stock} in stock)")
}
```

Plus one line in `USAGE`, and a unit test or two beside the existing ones.

The compiler does a lot of the navigation for you. Add the enum variant first and `run` stops compiling, because its `match` is no longer exhaustive. That is a strong argument for the crate's style of matching every variant by name instead of ending with `_ =>`.

Notice what you didn't write. The error for an unknown SKU comes from `get_mut`; the "must be a whole number" message from `number`; the usage message from `usage`; saving from the line after the `match` in `run`. Reusing those helpers is what keeps your command's behaviour identical to its neighbours. The common mistake here is to write fresh code that works but is subtly different: a new error string, a `parse::<u32>().unwrap()`, a second call to `store::save`.

The order of the parse arms matters: the exact shape must come before the `["ship", ..]` catch-all, or the catch-all swallows valid input. The compiler warns about the unreachable arm if you get it backwards.

`saturating_sub` is a placeholder that stops at zero. Silently shipping fewer than asked is wrong, and stretch 2 fixes it.

<!-- stage: stretch1 -->
Adding a field to a serialised struct is a change to a file format, and files outlive code. Add `pub reorder_level: u32` and nothing else, and every existing inventory file fails to load with "missing field `reorder_level`". The fixture test is there to make that failure visible before a user finds it.

```rust
// model.rs: the field on Item
/// Reorder when the quantity falls to this level. Zero means no level is
/// set, which is also what files written before the field existed get.
#[serde(default)]
pub reorder_level: u32,

// model.rs: Inventory
/// Sets the quantity at which an item should be reordered. Zero clears it.
pub fn set_reorder_level(&mut self, sku: &str, level: u32) -> Result<()> {
    self.get_mut(sku)?.reorder_level = level;
    Ok(())
}

/// Items that have a reorder level and are at or below it, in SKU order.
pub fn low_stock(&self) -> Vec<&Item> {
    self.items
        .iter()
        .filter(|item| item.reorder_level > 0 && item.quantity <= item.reorder_level)
        .collect()
}

// cli.rs: parse
["reorder", sku, level] => Ok(Command::Reorder {
    sku: sku.to_string(),
    level: number("level", level)?,
}),
["reorder", ..] => Err(usage("reorder <sku> <level>")),

["low-stock"] => Ok(Command::LowStock),
["low-stock", ..] => Err(usage("low-stock")),

// cli.rs: run
Command::LowStock => return Ok(render_low_stock(&inventory)),
// ...
Command::Reorder { sku, level } => {
    inventory.set_reorder_level(&sku, level)?;
    format!("reorder level for {sku} set to {level}")
}

fn render_low_stock(inventory: &Inventory) -> String {
    let low = inventory.low_stock();
    if low.is_empty() {
        return "nothing to reorder".to_string();
    }
    low.iter()
        .map(|item| {
            format!(
                "{}: {} in stock (reorder at {})",
                item.sku, item.quantity, item.reorder_level
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
```

`#[serde(default)]` fills a missing key with `Default::default()`. That only works if the default means something sensible, so the design decision is really "zero means no level set", and `low_stock` has to honour it: without the `reorder_level > 0` check, every out-of-stock item in an old file would be flagged.

The alternative is `Option<u32>`, which serde also treats as optional. It models "not set" more honestly, at the price of `Option` handling everywhere and `null`s in the file. For a threshold where zero is useless anyway, the plain integer is the lighter choice. If you ever need a default that isn't the type's default, `#[serde(default = "some_function")]` does that.

Keeping `Item::new` at four arguments means none of the existing callers or tests change. That is the same compatibility thinking applied to the Rust API.

`LowStock` returns early like `List`: a read-only command has no business rewriting the file.

Compatibility runs the other way too. serde's docs say that without `#[serde(deny_unknown_fields)]`, "unknown fields are ignored for self-describing formats like JSON". So last month's `inventory`, given a file with levels in it, loads it happily, and its next save writes the file without them: the levels are lost without a word. `deny_unknown_fields` would make the old program refuse the file instead, at the cost of refusing every file a newer version writes. Which one you want depends on who runs old copies; the test that reads the saved file as a `serde_json::Value` is there to pin what's on disk, not what this version's `Item` makes of it.

The unit test says the same about one item, the way the crate's tests do, and it keeps a sample of the old format in the code, where the next person to add a field will find it:

```rust
#[test]
fn an_item_written_before_reorder_levels_has_none() {
    let old = r#"{"sku": "bolt-m8", "name": "M8 bolt", "quantity": 40, "unit_price_pence": 12}"#;
    let item: Item = serde_json::from_str(old).unwrap();
    assert_eq!(item.reorder_level, 0);
}
```

<!-- stage: stretch2 -->
`saturating_sub` hid a real problem. The fix has two halves: detect it without changing anything, and report it with enough context that the person at the terminal knows what to do next.

```rust
// error.rs
/// `ship` asked for more units than there are.
#[error("cannot ship {requested} x {sku}: {}", in_stock(*.available))]
InsufficientStock {
    sku: String,
    requested: u32,
    available: u32,
},

/// How much is left, for a message: "only 40 in stock", or "none in stock".
fn in_stock(available: u32) -> String {
    match available {
        0 => "none in stock".to_string(),
        n => format!("only {n} in stock"),
    }
}

// model.rs
pub fn ship(&mut self, sku: &str, quantity: u32) -> Result<u32> {
    let item = self.get_mut(sku)?;
    item.quantity = item.quantity.checked_sub(quantity).ok_or_else(|| {
        InventoryError::InsufficientStock {
            sku: sku.to_string(),
            requested: quantity,
            available: item.quantity,
        }
    })?;
    Ok(item.quantity)
}
```

`checked_sub` returns `None` instead of wrapping or panicking, and `ok_or_else` turns that into the error. Because the `?` leaves the function before the assignment happens, a refused shipment can't half-apply. An `if quantity > item.quantity { return Err(..) }` guard is just as good; what matters is that the check and the change can't get out of step.

The variant is Bank import's lesson applied: named fields, so a caller can match on the numbers rather than parse a sentence. What's new is the message's ending. thiserror's docs say the message can take "additional format args, which may be arbitrary expressions", and that in them a named field is written `.var`. It arrives as a reference, which is why `in_stock` is handed `*.available`: without the `*`, **E0308** "mismatched types", "expected `u32`, found `&u32`". `Io` was already doing the same with `.path.display()`, which is where a reader of this crate learns the form.

`Io` and `Format` also put their `source`'s text in their message, which Bank import warned prints the cause twice when something walks the chain. In this crate nothing does: `main` prints `{error}` and stops. That's the house style, like the doc comment at the top of `error.rs` (lower case, no trailing full stop), and adding to it means following it, not fixing it in passing.

`get_mut(sku)?` stays first, so asking for a thousand of something that doesn't exist is still "no item with SKU", not "insufficient stock".

Nothing changes in `cli::run`. The `?` after `inventory.ship(..)` returns before `store::save` is reached, so the file on disk is untouched. Load, change in memory, save only on success: that structure was already there, and the test that compares the file's bytes before and after is checking you didn't disturb it.

<!-- stage: stretch3 -->
Configuration usually comes from several places with a precedence between them. The trick to keeping that testable is to split *deciding* from *gathering*. `resolve_path` is a pure function: three possible sources in, one path out. Only `main` touches the real environment.

```rust
// store.rs
/// The environment variable that names the inventory file.
pub const FILE_ENV_VAR: &str = "INVENTORY_FILE";

/// Decides which inventory file to use.
///
/// The `--file` flag wins, then the value of the [`FILE_ENV_VAR`] environment
/// variable, then [`DEFAULT_FILE`]. A variable that is set but empty counts
/// as not set.
///
/// ```
/// use inventory::store::resolve_path;
/// use std::ffi::OsString;
/// use std::path::PathBuf;
///
/// let from_env = Some(OsString::from("shop.json"));
/// assert_eq!(resolve_path(None, from_env.clone()), PathBuf::from("shop.json"));
///
/// let flag = Some(PathBuf::from("van.json"));
/// assert_eq!(resolve_path(flag, from_env), PathBuf::from("van.json"));
///
/// assert_eq!(resolve_path(None, None), PathBuf::from("inventory.json"));
/// ```
pub fn resolve_path(flag: Option<PathBuf>, env_value: Option<OsString>) -> PathBuf {
    flag.or_else(|| {
        env_value
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    })
    .unwrap_or_else(|| PathBuf::from(DEFAULT_FILE))
}

// cli.rs
pub fn parse_invocation(args: &[String]) -> Result<Invocation> {
    let (file, rest) = match args {
        [flag, path, rest @ ..] if flag == "--file" => (Some(PathBuf::from(path)), rest),
        [flag] if flag == "--file" => {
            return Err(InventoryError::Usage("--file needs a path".to_string()))
        }
        rest => (None, rest),
    };
    Ok(Invocation {
        file,
        command: parse(rest)?,
    })
}

// main.rs
let outcome = cli::parse_invocation(&args).and_then(|invocation| {
    let file = store::resolve_path(invocation.file, env::var_os(store::FILE_ENV_VAR));
    cli::run(invocation.command, &file)
});
```

Tide gauge's rule, again: had `resolve_path` called `env::var_os` itself, its tests would need to set a process-wide variable, and tests run side by side in one process. The difference from Tide gauge is only what's passed in. `units` had to ask for a variable, so it took a lookup; `resolve_path` has one variable that `main` names, so it takes the value. `var_os` rather than `var`, because a path in the environment needn't be Unicode, and `OsString` turns into a `PathBuf` without a check.

`parse_invocation` wraps `parse` and leaves it alone, so every existing caller and test still works. The `rest @ ..` binding hands the remainder of the slice to `parse` with no copying. Hand-rolled parsing like this suits a crate of four commands; past that, most Rust programs use `clap`, which isn't a dependency here. Its derive API turns a struct and an enum into the whole parser, help text and errors included:

```text
use clap::Parser;

#[derive(Parser)]
struct Cli {
    /// The inventory file
    #[arg(long, env = "INVENTORY_FILE", default_value = "inventory.json")]
    file: PathBuf,
    #[command(subcommand)]
    command: Command,        // an enum deriving clap::Subcommand: List, Ship { sku: String, quantity: u32 }, ...
}

let cli = Cli::parse();      // or Cli::try_parse_from(args) in a test
```

That needs clap's `derive` and `env` features. Notice what `env =` does: clap reads the process's environment itself while parsing, the thing this crate keeps out of the library, and it treats `INVENTORY_FILE=` as a `--file` with no value, an error, where `resolve_path` falls back to the default.

The doc test is documentation that can't go stale: `cargo test` compiles and runs it as an outside user of the crate, which is why it needs the full `use inventory::store::resolve_path;`. Level 8 comes back to doc tests.
