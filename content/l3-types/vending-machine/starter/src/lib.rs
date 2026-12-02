//! A vending machine: coins go in, snacks come out.
//!
//! All money is in pence. Slots are identified by a code such as `"A1"`.

/// A coin the machine accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coin {
    Five,
    Ten,
    Twenty,
    Fifty,
    Pound,
}

impl Coin {
    /// What the coin is worth, in pence.
    pub fn value(self) -> u32 {
        todo!()
    }
}

/// The machine: what's in each slot, and how much money has been put in.
///
/// Add your own fields. You'll want a `std::collections::HashMap` keyed by
/// slot code for the stock, and a running balance. `Default` is derived so
/// that `Machine::default()` gives you an empty machine once the fields exist.
#[derive(Debug, Default)]
pub struct Machine {}

impl Machine {
    /// An empty machine with a zero balance.
    pub fn new() -> Self {
        todo!()
    }

    /// Fills a slot. A new code creates the slot; an existing code gets the
    /// new name and price, and `quantity` more items on top of what's there.
    pub fn stock(&mut self, code: &str, name: &str, price: u32, quantity: u32) {
        todo!()
    }

    /// Takes a coin and adds its value to the balance.
    pub fn insert(&mut self, coin: Coin) {
        todo!()
    }

    /// Money inserted and not yet spent, in pence.
    pub fn balance(&self) -> u32 {
        todo!()
    }

    /// The price of the item in a slot, or `None` if there's no such slot.
    pub fn price_of(&self, code: &str) -> Option<u32> {
        todo!()
    }

    /// How many items are left in a slot. An unknown slot holds zero.
    pub fn quantity(&self, code: &str) -> u32 {
        todo!()
    }
}
