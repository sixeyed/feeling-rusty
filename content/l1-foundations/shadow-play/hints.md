<!-- stage: core -->
Read one error from top to bottom before fixing anything. Each has three parts: what went wrong, the exact line with markers under it, and usually a `help:` section. What do all six errors have in common?

---

In Rust a variable can't be changed after it gets its first value unless you ask for that with `let mut`. Changing includes calling a method that alters the value, such as `push` on a `String` or a `Vec`. Function parameters follow the same rule. For the failing test, look up shadowing: a second `let` with the same name makes a brand new variable, it doesn't update the old one.

---

Add `mut` where each `help:` points: after `let` for `total`, `sign`, `posts` and `remaining`, and before the parameter name in `altitude_after(mut start: u32, ...)`. Then look at the warning about an unused variable in `days_on_target`. The `let` inside the `if` creates a second `days` that vanishes at the closing bracket. Make the outer one `mut` and change the inner line to update it, with no `let`.

<!-- stage: stretch1 -->
Each error names two types: the one the compiler expected and the one it found. For each error, decide which of the two the doc comment needs, and where the other one came from.

---

A variable keeps one type for its whole life, even a `mut` one. To reuse a name for a different type, declare it again with `let`: that is shadowing, and here it is the right tool. Where the compiler says a type is ambiguous or that annotations are needed, write the type after the name: `let x: u32 = ...`. Rust never converts between number types by itself; you do it with `f64::from(x)`, `u64::from(x)` or `as`.

---

In `letters_to_carve`, drop the `mut` and put `let` in front of the second assignment. In `round_trip_km` the compiler offers `i32`, but look at the return type and choose the type that matches. In `tidy_distance`, pick a type that can hold `7.5`. In `pace`, convert `minutes` to `f64` before dividing. In `total_metres`, the suggested `.into()` converts *after* multiplying, when the `u32` has already overflowed; convert each number to `u64` first and then multiply.

<!-- stage: stretch2 -->
Look for `()` in the error messages. That is the "nothing" value. In each case, something was meant to produce a number or a character and produced nothing instead. Find where the value got lost.

---

The value of a block is its last expression, but only if that line has no semicolon. A semicolon turns it into a statement and the block's value becomes `()`. `if` is an expression too: every branch must give the same type, and if you use the result there must be an `else`, or there would be no value when the condition is false.

---

In `hours_needed` and inside the block in `snacks`, take the semicolon off the last line. In `grade`, the compiler suggests changing `'C'` to match `"B"`, but check the return type: it is `"B"` that is wrong, and single quotes make a `char`. In `water_litres`, give the `if` an `else` branch with the extra litres for a day that isn't hot.

<!-- stage: stretch3 -->
For each variable in the errors, trace every route through the function. Is there a route that reaches the line where the variable is read without passing a line that sets it? The compiler lists the routes it is worried about.

---

Rust won't let you read a variable before it definitely has a value, and it has no default values: an integer doesn't start at zero unless you say so. A `let` inside a block is gone at the closing bracket. Writing `let x;` and assigning once later is allowed, as long as every route assigns it. A variable that is updated in a loop needs both a starting value and `mut`.

---

`finish_hour`: the two `finish` variables each live only inside their own branch. Either declare `let finish;` above the `if` and assign it in both branches, or drop the variable and let the `if`/`else` be the function's value. `party_label`: add the missing `else` for large groups. `highest_point`: start with `let mut highest = 0;`. `total_climb`: `climb` starts at `0` and needs `mut`; `previous` needs `mut` too, and its starting value should be `readings[0]`, so the first reading doesn't count as a climb from sea level.
