<!-- stage: core -->
A rule is called just like a function. `sale_total` is the only one of the four that needs a loop; the other three are short, and two of them can let `sale_total` do the work.

---

`rule(price)` gives the sale price for one item, and `a.min(b)` gives the smaller of two numbers. `saturating_sub` subtracts but stops at zero instead of overflowing. A closure that gives back exactly the price it was given leaves a basket at its marked prices.

---

In `sale_total`, loop over the prices and add to a running total whichever is lower, the rule's answer or the marked price. `savings` is two calls to `sale_total`, one with a rule that changes nothing and one with `rule`, and a subtraction. `money_off` is a single call to `sale_total`, passing a closure written in place that uses `pence`.

<!-- stage: stretch1 -->
`ring_up` is `sale_total` again, collecting prices instead of adding them, with a different trait in the signature. For `three_for_two`, the closure needs to know how many items it has seen, and somewhere to keep that number between calls.

---

A closure that changes a variable it captured is `FnMut`, and calling one needs the parameter declared `mut`. `push` adds to a `Vec`. `%` gives the remainder of a division, so a count that divides by 3 exactly marks every third item.

---

Copy the brief's `ring_up` signature, `mut` included; its body is `sale_total`'s loop, pushing each charged price onto a `Vec` instead of adding it to a total. In `three_for_two`, declare a `mut` counter before calling `ring_up`; in the closure, add one to it first, then let its remainder by 3 choose between nothing and the price.

<!-- stage: stretch2 -->
There are three pieces: the voucher, a function that takes a rule it calls once, and a function that makes such a rule. Think about how many times each rule gets called, and who owns what the closure uses.

---

`impl FnOnce` is the bound for a closure that's called once, and every closure meets it. A function returns a closure the way it returns anything else, as its last expression with no semicolon. `move` before a closure's bars makes it take what it captures by value.

---

`new` builds the `code` with `to_string`, and `redeem` gives back one field. In `checkout`, get the total at marked prices from a core function, call `voucher` once on it, keep what it gives back in a variable, and charge the smaller of the two. `with_voucher`'s last expression is a `move` closure that compares the total with `min_spend` and redeems the voucher in one branch only.

<!-- stage: stretch3 -->
Both functions end the way `with_voucher` did, but the rules they make must work every time they're called, not just once.

---

Integer division drops the remainder, so working out a discount with `*` and then `/ 100` rounds it down for you. `min` can cap a number. A rule that applies two rules in turn passes the price to one and the result to the other.

---

In `percent_off`, return a `move` closure that works out the discount on the price it's given, with `percent` capped at 100, and takes it off. In `both`, copy the brief's signature and return a `move` closure that calls `first` with the price, then `second` with what `first` gave back.
