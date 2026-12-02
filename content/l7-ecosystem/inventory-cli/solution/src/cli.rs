//! The command line: parsing arguments into a [`Command`] and running it.
//!
//! `parse` and `run` are separate so each can be tested without the other,
//! and neither prints: `run` returns the text for `main` to show.

use crate::error::{InventoryError, Result};
use crate::model::{Inventory, Item};
use crate::store;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// Shown when the arguments make no sense at all.
pub const USAGE: &str = "\
usage: inventory [--file <path>] <command>

commands:
  list                                     show everything in stock
  add <sku> <name> <quantity> <price>      add a new item (price in pence)
  remove <sku>                             delete an item
  receive <sku> <quantity>                 book stock in
  ship <sku> <quantity>                    book stock out
  reorder <sku> <level>                    set the level at which to reorder
  low-stock                                show items at or below their level

The file is --file if given, then $INVENTORY_FILE, then inventory.json.";

/// One thing the user can ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    List,
    Add {
        sku: String,
        name: String,
        quantity: u32,
        unit_price_pence: u64,
    },
    Remove {
        sku: String,
    },
    Receive {
        sku: String,
        quantity: u32,
    },
    Ship {
        sku: String,
        quantity: u32,
    },
    Reorder {
        sku: String,
        level: u32,
    },
    LowStock,
}

/// A whole command line: the global options and the command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// The inventory file named with `--file`, if any.
    pub file: Option<PathBuf>,
    pub command: Command,
}

/// Parses the global `--file <path>` option, then the command after it.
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

/// Turns the arguments after the program name into a [`Command`].
///
/// Each command has one arm that matches its exact shape, followed by a
/// catch-all arm that explains the shape when the arguments are wrong.
pub fn parse(args: &[String]) -> Result<Command> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["list"] => Ok(Command::List),
        ["list", ..] => Err(usage("list")),

        ["add", sku, name, quantity, price] => Ok(Command::Add {
            sku: sku.to_string(),
            name: name.to_string(),
            quantity: number("quantity", quantity)?,
            unit_price_pence: number("price", price)?,
        }),
        ["add", ..] => Err(usage("add <sku> <name> <quantity> <price>")),

        ["remove", sku] => Ok(Command::Remove {
            sku: sku.to_string(),
        }),
        ["remove", ..] => Err(usage("remove <sku>")),

        ["receive", sku, quantity] => Ok(Command::Receive {
            sku: sku.to_string(),
            quantity: number("quantity", quantity)?,
        }),
        ["receive", ..] => Err(usage("receive <sku> <quantity>")),

        ["ship", sku, quantity] => Ok(Command::Ship {
            sku: sku.to_string(),
            quantity: number("quantity", quantity)?,
        }),
        ["ship", ..] => Err(usage("ship <sku> <quantity>")),

        ["reorder", sku, level] => Ok(Command::Reorder {
            sku: sku.to_string(),
            level: number("level", level)?,
        }),
        ["reorder", ..] => Err(usage("reorder <sku> <level>")),

        ["low-stock"] => Ok(Command::LowStock),
        ["low-stock", ..] => Err(usage("low-stock")),

        [] => Err(InventoryError::Usage(USAGE.to_string())),
        [other, ..] => Err(InventoryError::Usage(format!(
            "unknown command `{other}`\n{USAGE}"
        ))),
    }
}

/// Runs a command against the inventory file at `file`.
///
/// Returns the text to print. Commands that change the inventory save it
/// before returning; if anything fails the file is left as it was.
pub fn run(command: Command, file: &Path) -> Result<String> {
    let mut inventory = store::load(file)?;
    let message = match command {
        Command::List => return Ok(render_list(&inventory)),
        Command::LowStock => return Ok(render_low_stock(&inventory)),
        Command::Add {
            sku,
            name,
            quantity,
            unit_price_pence,
        } => {
            inventory.add(Item::new(&sku, &name, quantity, unit_price_pence))?;
            format!("added {sku}")
        }
        Command::Remove { sku } => {
            let item = inventory.remove(&sku)?;
            format!("removed {} ({})", item.sku, item.name)
        }
        Command::Receive { sku, quantity } => {
            let in_stock = inventory.receive(&sku, quantity)?;
            format!("received {quantity} x {sku} ({in_stock} in stock)")
        }
        Command::Ship { sku, quantity } => {
            let in_stock = inventory.ship(&sku, quantity)?;
            format!("shipped {quantity} x {sku} ({in_stock} in stock)")
        }
        Command::Reorder { sku, level } => {
            inventory.set_reorder_level(&sku, level)?;
            format!("reorder level for {sku} set to {level}")
        }
    };
    store::save(file, &inventory)?;
    Ok(message)
}

/// The usage error for one command.
fn usage(shape: &str) -> InventoryError {
    InventoryError::Usage(format!("usage: inventory {shape}"))
}

/// Parses a numeric argument, naming it in the error.
fn number<T: FromStr>(what: &str, text: &str) -> Result<T> {
    text.parse()
        .map_err(|_| InventoryError::Usage(format!("{what} must be a whole number, got `{text}`")))
}

/// Formats pence as pounds, for example `1250` as `12.50`.
fn pounds(pence: u64) -> String {
    format!("{}.{:02}", pence / 100, pence % 100)
}

fn render_list(inventory: &Inventory) -> String {
    if inventory.items().is_empty() {
        return "nothing in stock".to_string();
    }
    let mut out = String::new();
    for item in inventory.items() {
        // Writing to a String cannot fail.
        let _ = writeln!(
            out,
            "{:<12} {:<20} {:>6} @ {:>8}",
            item.sku,
            item.name,
            item.quantity,
            pounds(item.unit_price_pence)
        );
    }
    let _ = write!(
        out,
        "total value: {}",
        pounds(inventory.total_value_pence())
    );
    out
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn parses_list() {
        assert_eq!(parse(&args("list")).unwrap(), Command::List);
    }

    #[test]
    fn parses_add() {
        assert_eq!(
            parse(&args("add bolt-m8 Bolt 40 12")).unwrap(),
            Command::Add {
                sku: "bolt-m8".to_string(),
                name: "Bolt".to_string(),
                quantity: 40,
                unit_price_pence: 12,
            }
        );
    }

    #[test]
    fn parses_remove_and_receive() {
        assert_eq!(
            parse(&args("remove bolt-m8")).unwrap(),
            Command::Remove {
                sku: "bolt-m8".to_string()
            }
        );
        assert_eq!(
            parse(&args("receive bolt-m8 10")).unwrap(),
            Command::Receive {
                sku: "bolt-m8".to_string(),
                quantity: 10
            }
        );
    }

    #[test]
    fn parses_ship() {
        assert_eq!(
            parse(&args("ship bolt-m8 3")).unwrap(),
            Command::Ship {
                sku: "bolt-m8".to_string(),
                quantity: 3
            }
        );
    }

    #[test]
    fn parses_the_file_option_before_the_command() {
        let invocation = parse_invocation(&args("--file stock.json list")).unwrap();
        assert_eq!(invocation.file, Some(PathBuf::from("stock.json")));
        assert_eq!(invocation.command, Command::List);
    }

    #[test]
    fn wrong_argument_count_shows_the_shape_of_the_command() {
        let error = parse(&args("receive bolt-m8")).unwrap_err();
        assert_eq!(
            error.to_string(),
            "usage: inventory receive <sku> <quantity>"
        );
    }

    #[test]
    fn a_bad_number_names_the_argument() {
        let error = parse(&args("receive bolt-m8 lots")).unwrap_err();
        assert_eq!(
            error.to_string(),
            "quantity must be a whole number, got `lots`"
        );
    }

    #[test]
    fn unknown_command_shows_the_full_usage() {
        let error = parse(&args("frobnicate")).unwrap_err();
        assert!(error
            .to_string()
            .starts_with("unknown command `frobnicate`"));
        assert!(error.to_string().contains("receive <sku> <quantity>"));
    }

    #[test]
    fn pounds_pads_the_pence() {
        assert_eq!(pounds(1250), "12.50");
        assert_eq!(pounds(5), "0.05");
    }
}
