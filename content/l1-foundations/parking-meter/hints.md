<!-- stage: core -->
Three small sums. For each one, ask what type every number in it has, and what integer division does with the part after the decimal point.

---

You'll need a `let mut` running total and a `for` loop for the coins, the `/` and `%` operators for the other two, and `as u32` (or `u32::from`) to turn a `u8` into a `u32`. Rust won't add a `u8` to a `u32` for you. Dividing two integers throws away the remainder.

---

In `coin_total`, each `coin` in `for coin in coins` is a reference to a `u8`: write `*coin` to get the number, then convert it before adding it to the total. In `minutes_bought`, multiply the pence by 60 *before* dividing by the rate; if you divide first, `90 / 120` is already `0`. In `hours_and_minutes`, return a tuple: one half uses `/ 60`, the other `% 60`.

<!-- stage: stretch1 -->
There are two separate things that can go wrong here, and they happen at different steps of the sum. Which step fails for a rate of zero, and which for a huge amount? Rust has a way to do each step that hands back "it didn't work" instead of panicking.

---

Every integer type has `checked_` methods that return an `Option` instead of panicking: `checked_mul` gives `None` on overflow, `checked_div` gives `None` when dividing by zero. An `Option<u32>` is either `Some(number)` or `None`, and `match` lets you handle both.

---

Call `pence.checked_mul(60)` and `match` on the result. In the `None` arm, return `None`. In the `Some(product)` arm, the answer is `product.checked_div(pence_per_hour)`, which is already an `Option<u32>`, so it needs no wrapping.

<!-- stage: stretch2 -->
Two numbers of different sizes have to meet. What happens to 70,000 if you force it into a type whose largest value is 65,535? Deal with that before you add anything, then think about what the addition itself should do at the top of the range.

---

`as` never fails: when the value doesn't fit, it silently keeps the low bits. So check against `u16::MAX` before converting, or use `u16::try_from(bought)`, which tells you when the value doesn't fit. For the addition, look at `saturating_add`, which stops at the type's maximum.

---

First make a `u16` from `bought`: if `bought > u16::MAX as u32` use `u16::MAX`, otherwise `bought as u16` is safe. Then return `remaining.saturating_add(that_value)`.

<!-- stage: stretch3 -->
Unsigned types can't hold "15 minutes over", so the subtraction has to happen in a type that can go negative. For the fine, think about the most negative `i32` there is: what is its positive counterpart, and does that fit in an `i32`?

---

Convert each `u16` to `i32` first (`i32::from(x)` or `x as i32`), then subtract. For the fine, you need the size of a negative number as a `u32`. Negating `i32::MIN` overflows, because `i32` has one more negative value than positive; `unsigned_abs` is the method that copes. `saturating_mul` handles the multiplication.

---

`balance` is `i32::from(paid_minutes) - i32::from(elapsed_minutes)`. In `fine_pence`, use `if balance >= 0 { 0 } else { ... }`; in the `else` branch take `balance.unsigned_abs()` to get the minutes overstayed as a `u32` and call `.saturating_mul(20)` on it.
