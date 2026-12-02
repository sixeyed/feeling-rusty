The corner shop's till needs to print receipts. Your code doesn't talk to a printer; it builds the text, and the till sends it on. Receipt paper is 28 characters wide, so everything has to line up exactly. Prices are kept as a whole number of pence in a `u32`: `1250` means 12.50. Whole pence can be added up all day without drifting, which is not true of `12.5` stored as a float.

<!-- stage: core -->
Fill in the two functions in `src/lib.rs`.

```rust
pub fn format_price(pence: u32) -> String
pub fn format_line(name: &str, pence: u32) -> String
```

- `format_price` turns pence into pounds and pence with a dot between them. There are always exactly two digits after the dot and at least one before it. No currency symbol.
- `format_line` is one line of the receipt, always 28 characters wide: the item name at the left of a 20-character column, then the formatted price at the right of an 8-character column. The gaps are filled with spaces. Names in this stage are never longer than 20 characters.

```rust
format_price(1250)            // "12.50"
format_price(5)               // "0.05"
format_line("Oat milk", 185)  // "Oat milk                1.85"
format_line("Tea", 5)         // "Tea                     0.05"
```

The tests compare strings exactly, so every space counts.

<!-- stage: stretch1 -->
Now the whole receipt, as one multi-line `String`.

```rust
pub fn format_receipt(shop: &str, items: &[(&str, u32)]) -> String
```

`items` is a borrowed list of `(name, pence)` pairs, in the order they were scanned. The receipt has these lines, top to bottom:

1. A header: the shop name with one space either side of it, centred in 28 characters, with `=` filling the rest. If the leftover space is an odd number, the extra `=` goes on the right.
2. One line per item, exactly as `format_line` makes them.
3. A rule: 28 `-` characters.
4. The total of all the prices, formatted like an item whose name is `TOTAL`.

Every line ends with a newline (`\n`), including the last one.

```rust
format_receipt("CORNER SHOP", &[("Oat milk", 185), ("Bread", 120)])
```

gives this text:

```text
======= CORNER SHOP ========
Oat milk                1.85
Bread                   1.20
----------------------------
TOTAL                   3.05
```

A receipt with no items still has its header, rule and a total of `0.00`.

<!-- stage: stretch2 -->
Fruit and veg are sold by weight, and the scales report kilos as an `f64`. This is the one place a float gets into the till, and it has to be turned back into whole pence straight away.

```rust
pub fn weighed_price(kilos: f64, pence_per_kilo: u32) -> u32
pub fn format_weighed_line(name: &str, kilos: f64, pence_per_kilo: u32) -> String
```

- `weighed_price` is the weight times the price per kilo, rounded to the nearest penny. Exactly half a penny rounds up.
- `format_weighed_line` is a 28-character receipt line like the others. Its left column holds the name, a space, the weight with exactly three decimal places, and `kg`. Its right column holds the weighed price. Names in the tests are short enough for all that to fit in 20 characters.

```rust
weighed_price(0.5, 199)                    // 100  (99.5 pence, rounded up)
weighed_price(1.15, 100)                   // 115
format_weighed_line("Carrots", 1.15, 100)  // "Carrots 1.150kg         1.15"
```

<!-- stage: stretch3 -->
The deli has started stocking things with long and accented names, and the receipts have gone ragged. Two changes.

First, change `format_line` so a line is 28 characters wide whatever the name is. A name longer than 20 characters is cut down to its first 20. "Characters" means characters, not bytes: `è` is one character on the paper even though it takes two bytes in a `String`.

```rust
format_line("Extra mature farmhouse cheddar", 475)  // "Extra mature farmhou    4.75"
format_line("Crème fraîche", 210)                   // "Crème fraîche           2.10"
```

Second, the till keeps an audit log with one line per item sold. Names go into the log in full, wrapped in double quotes, with anything awkward inside them (quotes, tabs, newlines) escaped the way Rust would write it in source code.

```rust
pub fn audit_line(name: &str, pence: u32) -> String
```

```rust
audit_line("Oat milk", 185)   // item="Oat milk" pence=185
audit_line("6\" nails", 450)  // item="6\" nails" pence=450
```

The second result has a real backslash in it: the output is 26 characters long.
