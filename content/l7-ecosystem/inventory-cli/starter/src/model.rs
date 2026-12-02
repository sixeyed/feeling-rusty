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
}

impl Item {
    /// Creates an item.
    pub fn new(sku: &str, name: &str, quantity: u32, unit_price_pence: u64) -> Self {
        Item {
            sku: sku.to_string(),
            name: name.to_string(),
            quantity,
            unit_price_pence,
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
    fn total_value_sums_every_item() {
        assert_eq!(stocked().total_value_pence(), 40 * 12 + 200 * 5);
    }
}
