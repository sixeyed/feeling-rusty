mod common;

use common::{run, stocked};
use inventory::model::{Inventory, Item};
use inventory::InventoryError;
use std::fs;

fn bolts() -> Inventory {
    let mut inventory = Inventory::new();
    inventory.add(Item::new("bolt-m8", "Bolt", 40, 12)).unwrap();
    inventory
}

#[test]
fn shipping_more_than_is_in_stock_is_refused() {
    let error = bolts().ship("bolt-m8", 41).unwrap_err();
    match error {
        InventoryError::InsufficientStock {
            sku,
            requested,
            available,
        } => {
            assert_eq!(sku, "bolt-m8");
            assert_eq!(requested, 41);
            assert_eq!(available, 40);
        }
        other => panic!("expected InsufficientStock, got {other:?}"),
    }
}

#[test]
fn the_message_says_what_was_asked_for_and_what_there_is() {
    let error = bolts().ship("bolt-m8", 50).unwrap_err();
    assert_eq!(
        error.to_string(),
        "cannot ship 50 x bolt-m8: only 40 in stock"
    );
}

#[test]
fn with_nothing_left_the_message_says_none() {
    let mut inventory = bolts();
    inventory.ship("bolt-m8", 40).unwrap();
    let error = inventory.ship("bolt-m8", 3).unwrap_err();
    assert!(matches!(
        error,
        InventoryError::InsufficientStock { available: 0, .. }
    ));
    assert_eq!(error.to_string(), "cannot ship 3 x bolt-m8: none in stock");
}

#[test]
fn a_refused_shipment_leaves_the_quantity_alone() {
    let mut inventory = bolts();
    let _ = inventory.ship("bolt-m8", 41);
    assert_eq!(inventory.get("bolt-m8").unwrap().quantity, 40);
}

#[test]
fn shipping_every_last_one_is_allowed() {
    let mut inventory = bolts();
    assert_eq!(inventory.ship("bolt-m8", 40).unwrap(), 0);
}

#[test]
fn an_unknown_sku_is_still_reported_as_unknown() {
    let error = bolts().ship("washer", 1000).unwrap_err();
    assert!(matches!(error, InventoryError::UnknownSku(_)));
}

#[test]
fn a_refused_ship_command_does_not_touch_the_file() {
    let (_dir, file) = stocked();
    let before = fs::read(&file).unwrap();

    let error = run("ship nut-m8 201", &file).unwrap_err();

    assert!(matches!(error, InventoryError::InsufficientStock { .. }));
    assert_eq!(fs::read(&file).unwrap(), before);
}
