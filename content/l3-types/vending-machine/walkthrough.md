<!-- stage: core -->
Start with the data. A slot has a name, a price and a quantity, and those three always travel together, so they make a struct. The machine has many slots found by code, which is a `HashMap<String, Slot>`, and one running balance. `Slot` stays private: callers talk to the machine through methods, so you're free to change how stock is stored later.

```rust
use std::collections::HashMap;

impl Coin {
    pub fn value(self) -> u32 {
        match self {
            Coin::Five => 5,
            Coin::Ten => 10,
            Coin::Twenty => 20,
            Coin::Fifty => 50,
            Coin::Pound => 100,
        }
    }
}

#[derive(Debug)]
struct Slot {
    name: String,
    price: u32,
    quantity: u32,
}

#[derive(Debug, Default)]
pub struct Machine {
    slots: HashMap<String, Slot>,
    balance: u32,
}

impl Machine {
    pub fn new() -> Self {
        Self::default()
    }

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

    pub fn insert(&mut self, coin: Coin) {
        self.balance += coin.value();
    }

    pub fn balance(&self) -> u32 {
        self.balance
    }

    pub fn price_of(&self, code: &str) -> Option<u32> {
        self.slots.get(code).map(|slot| slot.price)
    }

    pub fn quantity(&self, code: &str) -> u32 {
        match self.slots.get(code) {
            Some(slot) => slot.quantity,
            None => 0,
        }
    }
}
```

`Coin::value` has no `_ =>` arm on purpose. If someone adds a `TwoPound` variant, this `match` stops compiling until they say what it's worth. A catch-all arm would have quietly returned something wrong.

`value` takes `self` by value, not `&self`, because `Coin` derives `Copy`: it's a tiny value and passing it around duplicates it, like a `u32`.

`get` and `get_mut` return an `Option` because the key might not be there, and `match` makes you handle both cases. In `stock`, the `Some(slot)` arm holds a `&mut Slot`, so assigning to its fields changes the slot inside the map.

`price_of` is written here with `Option::map`, which applies a small function to the value inside a `Some` and leaves `None` alone. A `match` with `Some(slot) => Some(slot.price)` and `None => None` arms means exactly the same thing and is a perfectly good answer at this level; clippy will suggest `map` when it sees it.

`#[derive(Default)]` builds a `Machine` from each field's default (an empty map and `0`), which is what `new` wants. A common mistake in `stock` is calling `insert` unconditionally, which replaces the old slot and loses its quantity.

<!-- stage: stretch1 -->
`vend` has one way to succeed and three to fail. Returning a `bool` would lose the reason, and returning a `String` message would force callers to compare text. An enum gives each failure a name, and variants can carry the detail that goes with them: which code was unknown, how many pence are missing.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum VendError {
    UnknownCode(String),
    SoldOut,
    InsufficientFunds { short_by: u32 },
}

impl Machine {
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
}
```

The shape is "check, check, check, then act". Every early return comes before the first line that modifies anything, so a refused vend can't leave the machine half-changed. If you subtract the price first and check the stock afterwards, you'll find yourself writing code to put the money back.

`let ... else` is a `match` for the case where one pattern lets you continue and everything else must leave the function. The long form is fine too:

```rust
let slot = match self.slots.get_mut(code) {
    Some(slot) => slot,
    None => return Err(VendError::UnknownCode(code.to_string())),
};
```

Two details. The subtraction `slot.price - self.balance` can't underflow, because it only runs when the balance is the smaller number. And `slot` borrows from `self.slots` while the code also reads and writes `self.balance`: that's allowed, because the compiler can see they are different fields of the same struct.

`Ok(slot.name.clone())` is a clone that earns its place. The slot must keep its name for the next customer, and the caller gets an owned `String` that lives independently of the machine.

On the caller's side, the payoff is an exhaustive `match` with destructuring:

```rust
match machine.vend("B2") {
    Ok(name) => println!("Enjoy your {name}"),
    Err(VendError::UnknownCode(code)) => println!("No slot {code}"),
    Err(VendError::SoldOut) => println!("Sold out"),
    Err(VendError::InsufficientFunds { short_by }) => println!("Insert {short_by}p more"),
}
```

<!-- stage: stretch2 -->
Parsing is a run of steps that can each fail: is there a first word, is it a known command, is there a second word, is that a number, is that number a coin. Written with `match` at every step, the real logic disappears under the error handling. The `?` operator fixes that: on an `Err` it returns that error from the enclosing function immediately, and on an `Ok` it unwraps the value and carries on.

```rust
impl Coin {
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

pub fn parse_coin(text: &str) -> Result<Coin, ParseError> {
    let pence: u32 = text
        .parse()
        .map_err(|_| ParseError::NotANumber(text.to_string()))?;
    Coin::from_pence(pence).ok_or(ParseError::NoSuchCoin(pence))
}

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
```

`?` needs the error it might return to be the function's own error type, so most of the work is getting each step into the shape `Result<_, ParseError>`:

- `words.next()` is an `Option<&str>`. `ok_or(error)` turns `Some(word)` into `Ok(word)` and `None` into `Err(error)`.
- `text.parse::<u32>()` fails with the standard library's own error type. `map_err` replaces it with ours. The `|_| ...` is a closure, a small inline function; here it ignores the original error and builds a `NotANumber`. Closures get a proper treatment at level 4.
- `parse_coin(value)?` already has the right error type, so it needs nothing extra. That's how a `NoSuchCoin` raised two calls down arrives at `parse_command`'s caller untouched.

`from_pence` does need a `_ => None` arm, unlike `value`: a `u32` has four billion possible values and only five are coins.

Matching on `verb` works because string literals are patterns. The last arm binds whatever didn't match to `other`, so it can go into the error.

`split_whitespace` is what makes `"  insert   100 "` work with no extra code: it skips runs of spaces and never yields an empty word. Using `split(' ')` instead is the usual slip here, and it produces empty strings between double spaces.

<!-- stage: stretch3 -->
Making change with the fewest coins sounds like a search problem, but for this set of coins the obvious method is also the best one: keep taking the largest coin that still fits. (That isn't true for every set of coins. With 1p, 3p and 4p coins, greedy makes 6p as 4+1+1 when 3+3 is better. Real currencies are designed so that greedy works.)

```rust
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

impl Machine {
    pub fn refund(&mut self) -> Option<Vec<Coin>> {
        let coins = make_change(self.balance)?;
        self.balance = 0;
        Some(coins)
    }
}
```

The return type does a lot of work. `Option<Vec<Coin>>` separates two results that are easy to confuse: `Some(vec![])` means "here is your change, and it's no coins", while `None` means "this amount can't be paid". If the function returned a bare `Vec<Coin>`, an empty vector would have to mean both, and a caller refunding 3p would think the job was done.

`refund` shows that `?` isn't only for `Result`. In a function returning `Option`, `?` on a `None` returns `None` straight away. Because that line comes before `self.balance = 0`, the balance is only cleared when there really are coins to hand over. It's the same "check before you change" ordering as `vend`.

`coins.push(coin)` inside a loop that uses `coin` again only compiles because `Coin` is `Copy`.

Things that go wrong here: listing the coins smallest first, which pays 85p as seventeen 5p pieces; checking `amount % 5 == 0` up front and returning early, which works but duplicates knowledge the loop already has (and breaks if a 1p coin is ever added); and clearing the balance before calling `make_change`, which loses the customer's 28p.

To take it further, give the machine an `apply(&mut self, command: Command)` method that matches on a parsed `Command` and calls `insert`, `vend` or `refund`. You'll have to decide what a single return type for all three looks like.
