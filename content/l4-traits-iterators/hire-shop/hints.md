<!-- stage: core -->
The trait and the `impl` lines are already written. All that's left is each type's answer to one question, worked out from its own fields.

---

Inside `impl Hire for Ladder`, `self` is a `&Ladder`, so `self.length_m` is there, just as in an ordinary method. An `if` / `else if` / `else` chain is an expression, so it can be the whole body of the method and give back the number.

---

In `Ladder`'s `daily_rate`, replace the `todo!` with an `if` chain on `self.length_m` that checks the bands from the shortest up, one branch per row of the table. `Drill`'s is a single `if` on `self.hammer` with an `else`. No semicolons after the prices, so the `if` expression is the method's result.

<!-- stage: stretch1 -->
The weekly deal is the same rule for every type except one. Work out how many days are actually charged, then multiply by the daily rate. The trait doesn't know any type's fields, but it does know one method every type has.

---

A default method's body can call the trait's other methods on `self`, so `self.daily_rate()` works inside `quote`. Integer division `/` and the remainder operator `%` split a number of days into full weeks and the days left over. To override the default for one type, write a method with the same name and signature in that type's `impl` block.

---

In the trait, below `daily_rate`, write `quote` with a body: turn `days` into the number of days to charge (five for each full week, plus the remainder), and multiply that by `self.daily_rate()`. Then add the `Van` struct as the brief gives it, and an `impl Hire for Van` with two methods: `daily_rate`, an `if` on `self.seats`, and `quote`, the days times the daily rate plus the fee.

<!-- stage: stretch2 -->
There are four pieces: three `Display` impls, each a copy of the brief's shape with different text, and one function. The function doesn't care which type it gets, only what it can do.

---

`write!` takes a format string and values like `format!`, so `{}` placeholders and `self`'s fields go in it as usual. The drill needs a choice between two texts, so its `fmt` body is an `if` with a `write!` in each branch. In `invoice`, `format!` can use `{item}` for the item's `Display` text, and `item.quote(days)` gives the price. Pick between `"day"` and `"days"` before the `format!`.

---

Add `use std::fmt;` at the top of `lib.rs`, then an `impl fmt::Display for ...` block for each of `Ladder`, `Drill` and `Van`, each with one `fmt` method that ends in `write!`. For `invoice`, copy the brief's signature, set a variable to `"day"` or `"days"` with an `if` on `days == 1`, and return a `format!` that puts together the item, the days, that word, a `£` and the quote.

<!-- stage: stretch3 -->
`dearer` needs `quote` to compare and `Display` to answer, on two items that may be different types. `Fleet`'s methods split into those that only store items and those that ask the items something.

---

Each type parameter gets its own line in a `where` clause, after the return type and before the `{`. `to_string()` turns either item into its name. For `cheapest`, `Vec::first` gives an `Option<&T>`, and `?` returns `None` from the method early if there isn't one.

---

In `dearer`, compare `b.quote(days)` with `a.quote(days)`, and only pick `b` when its quote is strictly higher, so a tie goes to `a`. Give `Fleet` a `Vec<T>` field; the first `impl<T>` block has `new`, `add` and `count`, with no bound. In the second block, the one with `where T: Hire`, `total_quote` loops over `&self.items` adding up quotes. `cheapest` keeps the best item so far as a `&T`, starting from the first, and loops over the items; whether it switches on a tie decides which one wins.
