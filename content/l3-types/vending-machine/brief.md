You're writing the brain of a vending machine. It holds snacks in coded slots (`"A1"`, `"B2"`), takes coins, and sells things when the money adds up. All amounts are whole pence. By the end, every way a sale can go wrong will be a value the caller can match on, not a message to read.

<!-- stage: core -->
The starter has a `Coin` enum with five variants and an empty `Machine` struct. Give `Machine` its fields and fill in the methods:

```rust
impl Coin {
    pub fn value(self) -> u32            // Five = 5, Ten = 10, Twenty = 20, Fifty = 50, Pound = 100
}

impl Machine {
    pub fn new() -> Self
    pub fn stock(&mut self, code: &str, name: &str, price: u32, quantity: u32)
    pub fn insert(&mut self, coin: Coin)
    pub fn balance(&self) -> u32
    pub fn price_of(&self, code: &str) -> Option<u32>
    pub fn quantity(&self, code: &str) -> u32
}
```

- The machine needs to remember, for each slot code, an item name, a price and how many are left. Keep the slots in a `HashMap` keyed by the code. What goes in the value is your design: a small struct of your own is the tidy choice.
- `stock` on a new code creates the slot. On a code that already exists it replaces the name and price and *adds* `quantity` to what is already there.
- `price_of` is `None` for a code the machine has never been stocked with. `quantity` is `0` for one.
- `balance` is the total value of the coins inserted so far.

```rust
let mut machine = Machine::new();
machine.stock("A1", "Crisps", 85, 4);
machine.stock("A1", "Crisps", 90, 6);
machine.price_of("A1");     // Some(90)
machine.quantity("A1");     // 10
machine.price_of("Z9");     // None

machine.insert(Coin::Fifty);
machine.insert(Coin::Twenty);
machine.balance();          // 70
```

<!-- stage: stretch1 -->
Time to sell something. Add this error type, exactly as written, and a `vend` method:

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum VendError {
    UnknownCode(String),
    SoldOut,
    InsufficientFunds { short_by: u32 },
}

impl Machine {
    pub fn vend(&mut self, code: &str) -> Result<String, VendError>
}
```

A successful vend takes the item's price off the balance, takes one item out of the slot, and returns `Ok` with the item's name.

It can fail in three ways, checked in this order:

1. no slot has that code: `UnknownCode`, carrying the code that was asked for
2. the slot is empty: `SoldOut`
3. the balance is less than the price: `InsufficientFunds`, where `short_by` is how many more pence are needed

A refused vend must leave the balance and the stock exactly as they were.

```rust
machine.stock("B2", "Flapjack", 120, 1);
machine.insert(Coin::Fifty);
machine.vend("B2");   // Err(VendError::InsufficientFunds { short_by: 70 })
machine.insert(Coin::Pound);
machine.vend("B2");   // Ok("Flapjack".to_string()), and the balance is now 30
machine.vend("B2");   // Err(VendError::SoldOut)
machine.vend("Q7");   // Err(VendError::UnknownCode("Q7".to_string()))
```

<!-- stage: stretch2 -->
The keypad sends the machine lines of text: `insert 50`, `select A1`, `refund`. Turn a line into a typed `Command`, with a precise error when it can't be done. Add these types as written:

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Insert(Coin),
    Select(String),
    Refund,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    MissingArgument,
    NotANumber(String),
    NoSuchCoin(u32),
}
```

and these three functions (the first is a new associated function on `Coin`, the other two are free functions):

```rust
impl Coin {
    pub fn from_pence(pence: u32) -> Option<Coin>
}

pub fn parse_coin(text: &str) -> Result<Coin, ParseError>
pub fn parse_command(input: &str) -> Result<Command, ParseError>
```

- `Coin::from_pence` is the reverse of `value`: `Some(coin)` for 5, 10, 20, 50 and 100, otherwise `None`.
- `parse_coin` reads a coin's value in pence. Text that isn't a whole number is `NotANumber` carrying the text; a number that isn't a coin is `NoSuchCoin` carrying the number.
- `parse_command` splits the input on whitespace. No words at all is `Empty`. The first word must be `insert`, `select` or `refund` (lower case); anything else is `UnknownCommand` carrying that word. `insert` and `select` need a second word, or the error is `MissingArgument`. For `insert`, the second word goes through `parse_coin` and its error is passed on unchanged. Words after the ones you need are ignored.

Each step can fail and each failure should end the function there and then. That's what the `?` operator is for; aim to write `parse_command` without a nested `match` on every `Result`.

```rust
parse_command("insert 50")     // Ok(Command::Insert(Coin::Fifty))
parse_command("  select  A1")  // Ok(Command::Select("A1".to_string()))
parse_command("insert 30")     // Err(ParseError::NoSuchCoin(30))
parse_command("insert")        // Err(ParseError::MissingArgument)
parse_command("shake")         // Err(ParseError::UnknownCommand("shake".to_string()))
```

<!-- stage: stretch3 -->
Customers want their money back. Add a free function that works out the coins, and a method that pays out the balance:

```rust
pub fn make_change(amount: u32) -> Option<Vec<Coin>>

impl Machine {
    pub fn refund(&mut self) -> Option<Vec<Coin>>
}
```

- `make_change` returns the fewest coins that add up to exactly `amount`, largest coin first. An amount of `0` is `Some` of an empty `Vec`. If no combination of coins can make the amount (3p, say, or 28p), it returns `None`.
- `refund` pays out the whole balance using `make_change` and sets the balance to zero. Prices don't have to be multiples of 5p, so a balance can end up as something like 28p; in that case `refund` returns `None` and the balance stays where it was.

```rust
make_change(85)    // Some(vec![Coin::Fifty, Coin::Twenty, Coin::Ten, Coin::Five])
make_change(28)    // None

machine.insert(Coin::Pound);
machine.insert(Coin::Twenty);
machine.refund();  // Some(vec![Coin::Pound, Coin::Twenty]), and the balance is 0
```
