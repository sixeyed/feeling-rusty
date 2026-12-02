mod common;

use common::{args, command, run, stocked};
use inventory::cli::{self, Command};
use inventory::model::{Inventory, Item};
use inventory::{store, InventoryError};

fn bolts() -> Inventory {
    let mut inventory = Inventory::new();
    inventory.add(Item::new("bolt-m8", "Bolt", 40, 12)).unwrap();
    inventory
}

#[test]
fn parses_the_ship_command() {
    assert_eq!(
        command("ship bolt-m8 3"),
        Command::Ship {
            sku: "bolt-m8".to_string(),
            quantity: 3
        }
    );
}

#[test]
fn ship_with_the_wrong_arguments_shows_its_shape() {
    for line in ["ship", "ship bolt-m8", "ship bolt-m8 3 extra"] {
        let error = cli::parse(&args(line)).unwrap_err();
        assert_eq!(
            error.to_string(),
            "usage: inventory ship <sku> <quantity>",
            "for `{line}`"
        );
    }
}

#[test]
fn ship_with_a_bad_quantity_names_the_argument() {
    let error = cli::parse(&args("ship bolt-m8 some")).unwrap_err();
    assert_eq!(
        error.to_string(),
        "quantity must be a whole number, got `some`"
    );
}

#[test]
fn full_usage_text_lists_ship() {
    assert!(cli::USAGE.contains("ship <sku> <quantity>"));
}

#[test]
fn shipping_takes_stock_out_and_returns_what_is_left() {
    let mut inventory = bolts();
    assert_eq!(inventory.ship("bolt-m8", 3).unwrap(), 37);
    assert_eq!(inventory.get("bolt-m8").unwrap().quantity, 37);
}

#[test]
fn shipping_an_unknown_sku_is_an_error() {
    let mut inventory = bolts();
    let error = inventory.ship("washer", 1).unwrap_err();
    assert!(matches!(error, InventoryError::UnknownSku(sku) if sku == "washer"));
}

#[test]
fn ship_command_says_what_happened_and_saves_it() {
    let (_dir, file) = stocked();

    let output = run("ship bolt-m8 3", &file).unwrap();

    assert_eq!(output, "shipped 3 x bolt-m8 (37 in stock)");
    let saved = store::load(&file).unwrap();
    assert_eq!(saved.get("bolt-m8").unwrap().quantity, 37);
    assert_eq!(saved.get("nut-m8").unwrap().quantity, 200);
}
