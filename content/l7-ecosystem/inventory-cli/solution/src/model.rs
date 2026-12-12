//! Items, the inventory that holds them, and the rules about stock.
//!
//! Nothing in here touches the file system or the terminal.

use crate::error::{InventoryError, Result};
use serde::{Deserialize, Serialize};

/// One line of stock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// Stock-keeping unit: the unique code for this item.
    pub sku: String,
    pub name: String,
    /// Units in stock.
    pub quantity: u32,
    /// Price of one unit, in pence.
    pub unit_price_pence: u64,
    /// Reorder when the quantity falls to this level. Zero means no level is
    /// set, which is also what files written before the field existed get.
    #[serde(default)]
    pub reorder_level: u32,
}

impl Item {
    /// Creates an item.
    pub fn new(sku: &str, name: &str, quantity: u32, unit_price_pence: u64) -> Self {
        Item {
            sku: sku.to_string(),
            name: name.to_string(),
            quantity,
            unit_price_pence,
            reorder_level: 0,
        }
    }

    /// What the stock of this item is worth, in pence.
    pub fn value_pence(&self) -> u64 {
        u64::from(self.quantity) * self.unit_price_pence
    }
}

/// Every item we stock, in SKU order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    items: Vec<Item>,
}

impl Inventory {
    /// Creates an empty inventory.
    pub fn new() -> Self {
        Self::default()
    }

    /// All items, sorted by SKU.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Looks up one item.
    pub fn get(&self, sku: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.sku == sku)
    }

    /// Adds a new item, keeping the list in SKU order.
    pub fn add(&mut self, item: Item) -> Result<()> {
        match self
            .items
            .binary_search_by(|probe| probe.sku.cmp(&item.sku))
        {
            Ok(_) => Err(InventoryError::DuplicateSku(item.sku)),
            Err(position) => {
                self.items.insert(position, item);
                Ok(())
            }
        }
    }

    /// Removes an item and returns it.
    pub fn remove(&mut self, sku: &str) -> Result<Item> {
        let position = self
            .items
            .iter()
            .position(|item| item.sku == sku)
            .ok_or_else(|| InventoryError::UnknownSku(sku.to_string()))?;
        Ok(self.items.remove(position))
    }

    /// Books stock in. Returns the new quantity.
    pub fn receive(&mut self, sku: &str, quantity: u32) -> Result<u32> {
        let item = self.get_mut(sku)?;
        item.quantity = item.quantity.saturating_add(quantity);
        Ok(item.quantity)
    }

    /// Books stock out. Returns the quantity left.
    ///
    /// Asking for more than there is changes nothing and fails with
    /// [`InventoryError::InsufficientStock`].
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

    /// What all the stock is worth, in pence.
    pub fn total_value_pence(&self) -> u64 {
        self.items.iter().map(Item::value_pence).sum()
    }

    /// Finds an item to change, or says which SKU was wrong.
    fn get_mut(&mut self, sku: &str) -> Result<&mut Item> {
        self.items
            .iter_mut()
            .find(|item| item.sku == sku)
            .ok_or_else(|| InventoryError::UnknownSku(sku.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stocked() -> Inventory {
        let mut inventory = Inventory::new();
        inventory
            .add(Item::new("nut-m8", "M8 nut", 200, 5))
            .unwrap();
        inventory
            .add(Item::new("bolt-m8", "M8 bolt", 40, 12))
            .unwrap();
        inventory
    }

    #[test]
    fn items_are_kept_in_sku_order() {
        let inventory = stocked();
        let skus: Vec<&str> = inventory.items().iter().map(|i| i.sku.as_str()).collect();
        assert_eq!(skus, ["bolt-m8", "nut-m8"]);
    }

    #[test]
    fn adding_a_duplicate_sku_is_refused() {
        let mut inventory = stocked();
        let error = inventory
            .add(Item::new("bolt-m8", "Another bolt", 1, 1))
            .unwrap_err();
        assert!(matches!(error, InventoryError::DuplicateSku(sku) if sku == "bolt-m8"));
        assert_eq!(inventory.items().len(), 2);
    }

    #[test]
    fn remove_returns_the_item() {
        let mut inventory = stocked();
        let removed = inventory.remove("nut-m8").unwrap();
        assert_eq!(removed.name, "M8 nut");
        assert!(inventory.get("nut-m8").is_none());
    }

    #[test]
    fn receive_adds_to_the_quantity() {
        let mut inventory = stocked();
        assert_eq!(inventory.receive("bolt-m8", 10).unwrap(), 50);
        assert_eq!(inventory.get("bolt-m8").unwrap().quantity, 50);
    }

    #[test]
    fn receive_for_an_unknown_sku_is_an_error() {
        let mut inventory = stocked();
        let error = inventory.receive("washer", 1).unwrap_err();
        assert!(matches!(error, InventoryError::UnknownSku(sku) if sku == "washer"));
    }

    #[test]
    fn ship_takes_from_the_quantity() {
        let mut inventory = stocked();
        assert_eq!(inventory.ship("bolt-m8", 15).unwrap(), 25);
        assert_eq!(inventory.get("bolt-m8").unwrap().quantity, 25);
    }

    #[test]
    fn ship_refuses_to_go_below_zero() {
        let mut inventory = stocked();
        let error = inventory.ship("bolt-m8", 41).unwrap_err();
        assert!(matches!(
            error,
            InventoryError::InsufficientStock {
                requested: 41,
                available: 40,
                ..
            }
        ));
        assert_eq!(inventory.get("bolt-m8").unwrap().quantity, 40);
    }

    #[test]
    fn low_stock_needs_a_level_to_be_set() {
        let mut inventory = stocked();
        assert!(inventory.low_stock().is_empty());
        inventory.set_reorder_level("nut-m8", 200).unwrap();
        assert_eq!(inventory.low_stock().len(), 1);
    }

    #[test]
    fn an_item_written_before_reorder_levels_has_none() {
        let old =
            r#"{"sku": "bolt-m8", "name": "M8 bolt", "quantity": 40, "unit_price_pence": 12}"#;
        let item: Item = serde_json::from_str(old).unwrap();
        assert_eq!(item.reorder_level, 0);
    }

    #[test]
    fn total_value_sums_every_item() {
        assert_eq!(stocked().total_value_pence(), 40 * 12 + 200 * 5);
    }
}
