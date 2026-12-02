<!-- stage: core -->
Decide what the machine has to remember before writing any method. Three facts per slot, looked up by code, plus one number for the money. Once the data is right the methods are a few lines each.

---

`match` on an enum must cover every variant, which is what makes `Coin::value` safe to extend later. For the stock, `HashMap<String, YourSlotStruct>` gives you `get(code)` returning `Option<&YourSlotStruct>` and `get_mut(code)` returning `Option<&mut YourSlotStruct>`; `match` on those with `Some(slot)` and `None` arms.

---

Define a private `struct Slot { name: String, price: u32, quantity: u32 }` and give `Machine` the fields `slots: HashMap<String, Slot>` and `balance: u32`. `new` can then be `Self::default()`. In `stock`, `match self.slots.get_mut(code)`: in the `Some(slot)` arm assign the name and price and `+=` the quantity; in the `None` arm build a `Slot` and `insert` it under `code.to_string()`. `price_of` and `quantity` are a `match` on `self.slots.get(code)`.

<!-- stage: stretch1 -->
Do all the checking before you change anything. If the first line that modifies the machine comes after the last line that can return an error, "a refused vend changes nothing" is true without any undo logic.

---

`Result<String, VendError>` means returning `Ok(name)` or `Err(some_variant)`. Variants that carry data are built like function calls or struct literals: `VendError::UnknownCode(code.to_string())`, `VendError::InsufficientFunds { short_by: ... }`. To get at the slot or leave early, `let Some(slot) = ... else { return Err(...); };` keeps the happy path unindented.

---

Fetch the slot with `self.slots.get_mut(code)`, returning `UnknownCode` if it's `None`. Then two `if` checks that `return Err(...)`: `slot.quantity == 0`, then `self.balance < slot.price` with `short_by: slot.price - self.balance`. Only after both: subtract one from `slot.quantity`, subtract the price from `self.balance`, and return `Ok(slot.name.clone())`. The clone is needed because the machine keeps its own copy of the name for the next sale.

<!-- stage: stretch2 -->
Write `parse_coin` first and get its tests passing; `parse_command` then has one fewer thing to worry about. In both, think of the work as a chain of steps where any step might fail.

---

`?` after a `Result` means "if this is `Err`, return it from my function now; otherwise give me the value inside". It only works when the error type already matches your function's. Two conversions get you there: `option.ok_or(error)` turns `None` into `Err(error)`, and `result.map_err(|_| error)` swaps a foreign error (like the one from `str::parse`) for yours. `input.split_whitespace()` gives an iterator whose `.next()` returns `Option<&str>`.

---

`parse_coin`: `let pence: u32 = text.parse().map_err(|_| ParseError::NotANumber(text.to_string()))?;` then finish with `Coin::from_pence(pence).ok_or(ParseError::NoSuchCoin(pence))`. `parse_command`: `let mut words = input.split_whitespace();`, take the first with `words.next().ok_or(ParseError::Empty)?`, and `match` on it as a string: the `"insert"` arm does `words.next().ok_or(ParseError::MissingArgument)?` and then `Ok(Command::Insert(parse_coin(value)?))`; the last arm is `other => Err(ParseError::UnknownCommand(other.to_string()))`.

<!-- stage: stretch3 -->
How would you count out 85p by hand from a tray of coins? You'd reach for the biggest coin that still fits, again and again. Then ask what is left over at the end when the amount was 28p.

---

Taking the largest coin that fits, repeatedly, gives the fewest coins for these denominations. Keep a `remaining` amount and a `Vec<Coin>`, and go through the coins from `Pound` down to `Five`. `Coin` is `Copy`, so you can push the same coin several times. In `refund`, `?` works on `Option` as well: in a function that returns `Option`, `make_change(x)?` returns `None` early if there is no change to give.

---

Loop `for coin in [Coin::Pound, Coin::Fifty, Coin::Twenty, Coin::Ten, Coin::Five]`, and inside it `while remaining >= coin.value()` push the coin and subtract its value. After the loops, return `Some(coins)` if `remaining == 0`, otherwise `None`. `refund` is three lines: `let coins = make_change(self.balance)?;`, set `self.balance = 0;`, return `Some(coins)`. Because the `?` comes first, a failed refund never reaches the line that clears the balance.
