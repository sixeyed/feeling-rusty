<!-- stage: core -->
The trait is already written, and so is `Ladder`'s `impl` line. Each type answers the same question from its own fields; `Drill` needs an `impl` block of its own before it can answer at all.

---

Inside `impl Hire for Ladder`, `self` is a `&Ladder`, so `self.length_m` is there, just as in an ordinary method. An `if` / `else if` / `else` chain is an expression, so it can be the whole body of the method and give back the number.

---

In `Ladder`'s `daily_rate`, replace the `todo!` with an `if` chain on `self.length_m` that checks the bands from the shortest up, one branch per row of the table. Below the `Drill` struct, add an `impl Hire for Drill` block shaped like `Ladder`'s, with a `daily_rate` whose signature matches the trait's and whose body is a single `if` on `self.hammer` with an `else`. No semicolons after the prices, so the `if` expression is the method's result.

<!-- stage: stretch1 -->
The weekly deal is the same rule for every type except one. Work out how many days are actually charged, then multiply by the daily rate. The trait doesn't know any type's fields, but it does know one method every type has.

---

A default method's body can call the trait's other methods on `self`, so `self.daily_rate()` works inside `quote`. Integer division `/` and the remainder operator `%` split a number of days into full weeks and the days left over. To override the default for one type, write a method with the same name and signature in that type's `impl` block.

---

The default `quote` goes in the trait, below `daily_rate`, as a method with a body; use `/` and `%` on `days` to find the days actually charged, and `self.daily_rate()` for the price of each. Then add the `Van` struct as the brief gives it, and an `impl Hire for Van` holding its own `daily_rate` and its own `quote`, which follows the van's rule instead of the weekly deal.

<!-- stage: stretch2 -->
There are four pieces: three `Display` impls, each a copy of the brief's shape with different text, and one function. The function doesn't care which type it gets, only what it can do.

---

`write!` takes a format string and values like `format!`, so `{}` placeholders and `self`'s fields go in it as usual. The drill needs a choice between two texts, so its `fmt` body is an `if` with a `write!` in each branch. In `invoice`, `format!` can use `{item}` for the item's `Display` text, and `item.quote(days)` gives the price. Pick between `"day"` and `"days"` before the `format!`.

---

Add `use std::fmt;` at the top of `lib.rs`, then an `impl fmt::Display for ...` block for each of `Ladder`, `Drill` and `Van`, each with one `fmt` method that ends in `write!`. For `invoice`, copy the brief's signature and build the line with one `format!`. Of the two things `T` must be able to do, `Display` supplies the item's name and `Hire` supplies the price; the singular or plural word is worked out before the `format!`.

<!-- stage: stretch3 -->
`dearer` needs `quote` to compare and `Display` to answer, on two items that may be different types. `Fleet`'s methods split into those that only store items and those that ask the items something.

---

Each type parameter gets its own line in a `where` clause, after the return type and before the `{`. `to_string()` turns either item into its name. For `cheapest`, `Vec::first` gives an `Option<&T>`, and `?` returns `None` from the method early if there isn't one.

---

`dearer`'s `where` clause goes between the return type and the opening `{`, with a line for `A` and a line for `B`, each needing `Hire` (to quote) and `Display` (to name the winner). Give `Fleet` a `Vec<T>` field. Put `new`, `add` and `count` in a plain `impl<T> Fleet<T>` block with no bound, and `total_quote` and `cheapest` in a second `impl<T> Fleet<T>` block with `where T: Hire` before its `{`. Both of those loop over `&self.items`; think about which comparison makes a tie go the way the brief says.
