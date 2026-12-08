<!-- stage: core -->
A rule is called just like a function. Only `sale_total` needs a loop; the other three are short, and two of them can let `sale_total` do the work.

---

`rule(price)` gives the sale price for one item, and `a.min(b)` gives the smaller of two numbers. `saturating_sub` subtracts but stops at zero instead of overflowing. A closure that gives back exactly the price it was given leaves a basket at its marked prices.

---

`sale_total` is a `for` loop over `prices` with a running total, and it's the one place the "never put a price up" rule needs to live. `savings` and `money_off` don't loop: both are built from calls to `sale_total`, and `money_off`'s closure is written in place, inside its call.

<!-- stage: stretch1 -->
`ring_up` is close to `sale_total`, but it collects prices instead of adding them, and it takes a different trait. For `three_for_two`, the closure needs to remember something between one call and the next.

---

A closure that changes a variable it captured is `FnMut`, and calling one needs the parameter declared `mut`. `push` adds to a `Vec`. `%` gives the remainder of a division.

---

`ring_up` is `sale_total`'s loop with a `Vec` in place of the total, under the brief's signature, `mut` included. `three_for_two` is a single call to `ring_up`, with a `mut` counter declared before the call and changed inside the closure.

<!-- stage: stretch2 -->
There are two pieces: the voucher, and a function that takes a rule it calls only once. Think about what `self` in `redeem` means for whoever calls it.

---

A method that takes `self` takes ownership, just as passing a value to a function does. `impl FnOnce` is the bound for a closure that's called once, and every closure meets it.

---

`Voucher`'s two methods go in an `impl Voucher` block below the struct, and each is one expression. In `checkout`, the total at marked prices can come from a core function; the line to be careful with is the one that calls `voucher`, because it can only happen once.

<!-- stage: stretch3 -->
All three functions end with a closure as their last expression. For each one, think about what that closure uses that belongs to the function making it.

---

`move` before a closure's bars makes it take everything it captures by value. Integer division drops the remainder, which is what rounds a discount down, as long as nothing is divided too early. `min` can cap a number.

---

Each body is one `move` closure. In `with_voucher` it uses the total to decide whether to redeem; in `percent_off` it works from its own copy of `percent`; in `both` it uses the two rules it captured.
