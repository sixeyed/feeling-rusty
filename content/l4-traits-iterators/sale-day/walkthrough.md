<!-- stage: core -->
`sale_total` doesn't know or care what the rule is. It calls it once for each price and keeps whichever is lower, the rule's answer or the marked price.

```rust
pub fn half_price(price: u32) -> u32 {
    price / 2
}

pub fn sale_total(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    let mut total = 0;
    for &price in prices {
        total += rule(price).min(price);
    }
    total
}

pub fn savings(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    sale_total(prices, |price| price) - sale_total(prices, rule)
}

pub fn money_off(prices: &[u32], pence: u32) -> u32 {
    sale_total(prices, |price| price.saturating_sub(pence))
}
```

`impl Fn(u32) -> u32` in argument position is a generic parameter without a name. Every closure has its own type, made up by the compiler, which you can't write down: two closures with identical text still have two different types. So each call to `sale_total` with a new closure gets its own copy of the function, made for that closure's type, just as `rate_of` got a copy for each type in Hire shop. The call to `rule` costs no more than a call to an ordinary function, and is often inlined away.

`half_price` is a plain function, and passing it by name works because function items implement the `Fn` traits too. That's handy when a rule is long enough to deserve a name, or is used in many places.

In `money_off`, the closure uses `pence`, a parameter of the function it's written in. A closure captures each variable in the least demanding way its body allows: here it only reads `pence`, so it borrows it. The test `a_closure_can_use_a_value_from_where_it_was_written` checks the captured variable afterwards for the same reason: the closure only borrowed it.

`savings` passes `rule` straight on. That moves it into `sale_total`, so `savings` can't use it again afterwards; the full-price total comes from a second rule, `|price| price`, which gives every price back unchanged. A loop adding up the prices would do the same job.

<!-- stage: stretch1 -->
`ring_up` is the same loop as `sale_total`, but it collects the prices, and its bound is `FnMut`.

```rust
pub fn ring_up(prices: &[u32], mut rule: impl FnMut(u32) -> u32) -> Vec<u32> {
    let mut receipt = Vec::new();
    for &price in prices {
        receipt.push(rule(price).min(price));
    }
    receipt
}

pub fn three_for_two(prices: &[u32]) -> Vec<u32> {
    let mut scanned = 0;
    ring_up(prices, |price| {
        scanned += 1;
        if scanned % 3 == 0 {
            0
        } else {
            price
        }
    })
}
```

The closure in `three_for_two` changes `scanned`, so it captures it by mutable borrow: it holds a `&mut` to the counter inside it. Calling it changes the closure's state, and Rust's rule for changing things applies, as it does to a `Vec` you push to: you need a mutable binding, and only one writer at a time. That's what `FnMut` means: callable through `&mut`. Hence the `mut` on the parameter, and the E0596 without it.

An `Fn` closure is callable through a shared `&`, so several parts of a program could call it at once, and it can't be allowed to change anything it captured. The compiler checks that against the body, which is where E0594 comes from.

`FnMut` is the weaker promise, and every `Fn` closure keeps it too, so `ring_up` accepts everything `sale_total` did, and more. When you write a function that takes a closure, ask for the least you need: `FnMut` if you call it repeatedly but one call at a time.

The counter lives in `three_for_two`, not in the closure. The closure borrows it mutably from where it's created until its last call, inside `ring_up`. During that time nothing else can touch `scanned`: reading it would be a second borrow alongside a `&mut`, which is E0502 or E0503, the Level 2 rule again. When `ring_up` returns, the closure has been dropped, and the counter could be read. The test reads `seen` after `ring_up` for exactly that reason.

<!-- stage: stretch2 -->
`checkout` calls its rule once, so `FnOnce` is all it asks for, and that is the bound every closure meets.

```rust
#[derive(Debug, PartialEq)]
pub struct Voucher {
    pub code: String,
    pub pence: u32,
}

impl Voucher {
    pub fn new(code: &str, pence: u32) -> Voucher {
        Voucher {
            code: code.to_string(),
            pence,
        }
    }

    pub fn redeem(self) -> u32 {
        self.pence
    }
}

pub fn checkout(prices: &[u32], voucher: impl FnOnce(u32) -> u32) -> u32 {
    let total = sale_total(prices, |price| price);
    voucher(total).min(total)
}

pub fn with_voucher(voucher: Voucher, min_spend: u32) -> impl FnOnce(u32) -> u32 {
    move |total| {
        if total >= min_spend {
            total.saturating_sub(voucher.redeem())
        } else {
            total
        }
    }
}
```

`redeem` takes `self`, so calling it gives the voucher away. A closure that does that has nothing left to give the second time, which is why it is only `FnOnce`, and why calling an `FnOnce` uses up the closure itself: the E0382 if `checkout` calls `voucher` twice. Call it once, and if you need its answer twice, keep the answer in a variable.

The three traits nest. Every closure is `FnOnce`. If it doesn't move anything out of its captures, it's also `FnMut`; if it doesn't change them either, it's also `Fn`. What decides is the body.

`move` is a different question. It decides how captures are taken, not which traits the closure has. Without it, a closure borrows what it only reads; with it, it takes everything by value. In `with_voucher`, the voucher would be taken by value anyway, because `redeem` needs to own it. It's `min_spend` that needs `move`: read through a borrow, it would be a reference to a parameter that is gone once `with_voucher` returns, which is the E0373. With `move` the closure keeps its own copy. And `move` doesn't make anything `FnOnce`: `percent_off` in the next stage returns a `move` closure that is `Fn`.

In return position, `impl FnOnce(u32) -> u32` stands for one concrete type that the function picks and the caller doesn't get to see, here this closure's type. The caller only knows what the bound says, so it can call the rule once.

<!-- stage: stretch3 -->
These are functions that make rules. Each returns a closure, and the closure takes what it needs with it.

```rust
pub fn percent_off(percent: u32) -> impl Fn(u32) -> u32 {
    move |price| price - price * percent.min(100) / 100
}

pub fn both(first: impl Fn(u32) -> u32, second: impl Fn(u32) -> u32) -> impl Fn(u32) -> u32 {
    move |price| second(first(price))
}
```

`percent_off`'s closure carries a copy of `percent`. Reading it doesn't change it, so the closure is `Fn`, even though it was made with `move`, and can be called as often as you like. `price * percent / 100` multiplies first, so integer division rounds the discount down; dividing first, `price / 100 * percent`, would throw away the pennies before the percentage is taken. Capping `percent` at 100 keeps the subtraction from underflowing.

`both` captures two closures. The closure it returns has to be `Fn`, so it can only reach what it captured through a shared reference, and calling `first` or `second` through one is only allowed if they are `Fn` too; with `FnOnce` parameters, each call would move one out of the returned closure, hence E0507. The traits pass through: a rule built from `Fn` rules is `Fn`. The result can go straight back into `both`, as one test does, because it's just another value that implements `Fn(u32) -> u32`.

`first` and `second` each have their own `impl Fn`, so each is its own type parameter and the caller can pass two different closures. Return position works differently: `impl Fn` there is one hidden type per function, chosen by its body. Each call to `both` with different arguments does give back a different type, because `both` itself is generic, but the caller never names it.

A list of different rules, in a `Vec`, is the one thing these tools can't do: each closure is a different type, and a `Vec` holds one. Storing mixed closures together needs trait objects, which come at Level 5.
