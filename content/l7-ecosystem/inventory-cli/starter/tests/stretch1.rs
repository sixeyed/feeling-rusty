mod common;

use common::{command, fixture, run, stocked, TempDir};
use inventory::cli::Command;
use inventory::model::{Inventory, Item};
use inventory::{store, InventoryError};
use std::fs;

#[test]
fn new_items_have_no_reorder_level() {
    assert_eq!(Item::new("bolt-m8", "Bolt", 40, 12).reorder_level, 0);
}

#[test]
fn files_written_before_reorder_levels_still_load() {
    let inventory = store::load(&fixture("inventory-v1.json")).unwrap();
    assert_eq!(inventory.items().len(), 3);
    assert!(inventory.items().iter().all(|item| item.reorder_level == 0));
    assert_eq!(inventory.get("nut-m8").unwrap().quantity, 200);
}

#[test]
fn reorder_levels_are_saved_and_loaded_back() {
    let dir = TempDir::new();
    let file = dir.file("inventory.json");
    fs::copy(fixture("inventory-v1.json"), &file).unwrap();

    let mut inventory = store::load(&file).unwrap();
    inventory.set_reorder_level("bolt-m8", 50).unwrap();
    store::save(&file, &inventory).unwrap();

    // Read the saved file as plain JSON, as an older or other program would.
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(saved["items"][0]["sku"], "bolt-m8");
    assert_eq!(saved["items"][0]["reorder_level"], 50);
    assert_eq!(saved["items"][1]["sku"], "nut-m8");
    assert_eq!(saved["items"][1]["reorder_level"], 0);
    let reloaded = store::load(&file).unwrap();
    assert_eq!(reloaded.get("bolt-m8").unwrap().reorder_level, 50);
    assert_eq!(reloaded.get("nut-m8").unwrap().reorder_level, 0);
}

#[test]
fn setting_a_level_for_an_unknown_sku_is_an_error() {
    let mut inventory = Inventory::new();
    let error = inventory.set_reorder_level("washer", 5).unwrap_err();
    assert!(matches!(error, InventoryError::UnknownSku(sku) if sku == "washer"));
}

#[test]
fn low_stock_is_everything_at_or_below_its_level() {
    let mut inventory = store::load(&fixture("inventory-v1.json")).unwrap();
    inventory.set_reorder_level("bolt-m8", 40).unwrap();
    inventory.set_reorder_level("nut-m8", 199).unwrap();

    let low: Vec<&str> = inventory
        .low_stock()
        .iter()
        .map(|item| item.sku.as_str())
        .collect();

    // The washers are at zero but have no level set, so nobody is asking.
    assert_eq!(low, ["bolt-m8"]);
}

#[test]
fn parses_the_reorder_and_low_stock_commands() {
    assert_eq!(
        command("reorder bolt-m8 50"),
        Command::Reorder {
            sku: "bolt-m8".to_string(),
            level: 50
        }
    );
    assert_eq!(command("low-stock"), Command::LowStock);
}

#[test]
fn commands_set_levels_and_report_low_stock() {
    let (_dir, file) = stocked();
    assert_eq!(run("low-stock", &file).unwrap(), "nothing to reorder");

    assert_eq!(
        run("reorder bolt-m8 50", &file).unwrap(),
        "reorder level for bolt-m8 set to 50"
    );
    assert_eq!(
        run("reorder nut-m8 200", &file).unwrap(),
        "reorder level for nut-m8 set to 200"
    );

    assert_eq!(
        run("low-stock", &file).unwrap(),
        "bolt-m8: 40 in stock (reorder at 50)\nnut-m8: 200 in stock (reorder at 200)"
    );
}
