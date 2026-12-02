//! A vending machine: coins go in, snacks come out.
//!
//! All money is in pence. Slots are identified by a code such as `"A1"`.

use std::collections::HashMap;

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
        match self {
            Coin::Five => 5,
            Coin::Ten => 10,
            Coin::Twenty => 20,
            Coin::Fifty => 50,
            Coin::Pound => 100,
        }
    }

    /// The coin worth exactly `pence`, if there is one.
    pub fn from_pence(pence: u32) -> Option<Coin> {
        match pence {
            5 => Some(Coin::Five),
            10 => Some(Coin::Ten),
            20 => Some(Coin::Twenty),
            50 => Some(Coin::Fifty),
            100 => Some(Coin::Pound),
            _ => None,
        }
    }
}

/// Why a vend was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum VendError {
    /// There is no slot with this code.
    UnknownCode(String),
    /// The slot exists but is empty.
    SoldOut,
    /// The balance doesn't cover the price; `short_by` more pence are needed.
    InsufficientFunds { short_by: u32 },
}

/// Something a customer can ask the machine to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Put a coin in.
    Insert(Coin),
    /// Choose the slot with this code.
    Select(String),
    /// Ask for the balance back.
    Refund,
}

/// Why a line of keypad input couldn't be understood.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The input was empty or all spaces.
    Empty,
    /// The first word isn't a command the machine knows.
    UnknownCommand(String),
    /// `insert` or `select` with nothing after it.
    MissingArgument,
    /// The coin value wasn't a whole number.
    NotANumber(String),
    /// A number, but no coin is worth that many pence.
    NoSuchCoin(u32),
}

/// One slot's worth of stock.
#[derive(Debug)]
struct Slot {
    name: String,
    price: u32,
    quantity: u32,
}

/// The machine: what's in each slot, and how much money has been put in.
#[derive(Debug, Default)]
pub struct Machine {
    slots: HashMap<String, Slot>,
    balance: u32,
}

impl Machine {
    /// An empty machine with a zero balance.
    pub fn new() -> Self {
        Self::default()
    }

    /// Fills a slot. A new code creates the slot; an existing code gets the
    /// new name and price, and `quantity` more items on top of what's there.
    pub fn stock(&mut self, code: &str, name: &str, price: u32, quantity: u32) {
        match self.slots.get_mut(code) {
            Some(slot) => {
                slot.name = name.to_string();
                slot.price = price;
                slot.quantity += quantity;
            }
            None => {
                let slot = Slot {
                    name: name.to_string(),
                    price,
                    quantity,
                };
                self.slots.insert(code.to_string(), slot);
            }
        }
    }

    /// Takes a coin and adds its value to the balance.
    pub fn insert(&mut self, coin: Coin) {
        self.balance += coin.value();
    }

    /// Money inserted and not yet spent, in pence.
    pub fn balance(&self) -> u32 {
        self.balance
    }

    /// The price of the item in a slot, or `None` if there's no such slot.
    pub fn price_of(&self, code: &str) -> Option<u32> {
        self.slots.get(code).map(|slot| slot.price)
    }

    /// How many items are left in a slot. An unknown slot holds zero.
    pub fn quantity(&self, code: &str) -> u32 {
        match self.slots.get(code) {
            Some(slot) => slot.quantity,
            None => 0,
        }
    }

    /// Sells one item from a slot: takes its price off the balance, takes it
    /// out of stock, and returns its name. A refused vend changes nothing.
    pub fn vend(&mut self, code: &str) -> Result<String, VendError> {
        let Some(slot) = self.slots.get_mut(code) else {
            return Err(VendError::UnknownCode(code.to_string()));
        };
        if slot.quantity == 0 {
            return Err(VendError::SoldOut);
        }
        if self.balance < slot.price {
            return Err(VendError::InsufficientFunds {
                short_by: slot.price - self.balance,
            });
        }
        slot.quantity -= 1;
        self.balance -= slot.price;
        Ok(slot.name.clone())
    }

    /// Pays the whole balance back as coins and resets it to zero. If the
    /// balance can't be paid out exactly, returns `None` and keeps it.
    pub fn refund(&mut self) -> Option<Vec<Coin>> {
        let coins = make_change(self.balance)?;
        self.balance = 0;
        Some(coins)
    }
}

/// Reads a coin from its value in pence, such as `"50"`.
pub fn parse_coin(text: &str) -> Result<Coin, ParseError> {
    let pence: u32 = text
        .parse()
        .map_err(|_| ParseError::NotANumber(text.to_string()))?;
    Coin::from_pence(pence).ok_or(ParseError::NoSuchCoin(pence))
}

/// Reads one line of keypad input: `insert 50`, `select A1` or `refund`.
pub fn parse_command(input: &str) -> Result<Command, ParseError> {
    let mut words = input.split_whitespace();
    let verb = words.next().ok_or(ParseError::Empty)?;
    match verb {
        "insert" => {
            let value = words.next().ok_or(ParseError::MissingArgument)?;
            Ok(Command::Insert(parse_coin(value)?))
        }
        "select" => {
            let code = words.next().ok_or(ParseError::MissingArgument)?;
            Ok(Command::Select(code.to_string()))
        }
        "refund" => Ok(Command::Refund),
        other => Err(ParseError::UnknownCommand(other.to_string())),
    }
}

/// The fewest coins that add up to `amount` pence, largest first, or `None`
/// if no combination of coins makes that amount exactly.
pub fn make_change(amount: u32) -> Option<Vec<Coin>> {
    const LARGEST_FIRST: [Coin; 5] = [
        Coin::Pound,
        Coin::Fifty,
        Coin::Twenty,
        Coin::Ten,
        Coin::Five,
    ];
    let mut remaining = amount;
    let mut coins = Vec::new();
    for coin in LARGEST_FIRST {
        while remaining >= coin.value() {
            coins.push(coin);
            remaining -= coin.value();
        }
    }
    if remaining == 0 {
        Some(coins)
    } else {
        None
    }
}
