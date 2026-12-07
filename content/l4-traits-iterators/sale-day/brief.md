It's sale day at a department store, and the tills need to know every discount going: half price on this, money off that, every third item free, a voucher on the whole basket. Each discount is a rule that takes a price in pence and gives back the sale price, and every rule is a closure. You're writing the library the tills call: functions that take rules, rules that keep count, a voucher that can only be used once, and functions that make new rules.

<!-- stage: core -->
In Left luggage you passed closures to `Option` methods: `|n| n + 1` is a small function written in place, with its arguments between the bars and its body after them. This time you write the functions that take them.

A function that takes a rule looks like this:

```rust
pub fn sale_total(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    // rule(price) calls it, like any function
}
```

`Fn(u32) -> u32` is a trait: "can be called with a `u32` and gives back a `u32`". `impl Fn(u32) -> u32` in a parameter means "any type that implements it", and is short for a generic function, `fn sale_total<F: Fn(u32) -> u32>(prices: &[u32], rule: F)`, the same as the bounds you wrote in Hire shop. Every closure has a type of its own that you can't write down, so a bound like this is how a function says which closures it takes.

Two things can be passed as `rule`. A closure, like `|price| price / 2`, and a plain function, by its name with no brackets: `sale_total(&prices, half_price)`. Functions implement the `Fn` traits too.

A closure can use variables from the code around it. In `|price| price.min(most_we_charge)`, `most_we_charge` isn't an argument; it's a local variable of the function the closure is written in. The closure *captures* it, and because the body only reads it, it captures it by borrowing it, so the variable is still there to use afterwards.

The starter has these four, with `todo!` bodies:

```rust
pub fn half_price(price: u32) -> u32
pub fn sale_total(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32
pub fn savings(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32
pub fn money_off(prices: &[u32], pence: u32) -> u32
```

- `half_price` halves a price, with a half penny rounded down. It's an ordinary function, and the tests pass it to `sale_total` as a rule.
- `sale_total` runs every price through the rule and adds up the results. A rule never puts a price up: if it gives back more than the marked price, the marked price is charged.
- `savings` is how much the rule takes off the basket: the total at marked prices, less the sale total.
- `money_off` takes `pence` off every price, but never below zero. Write it by calling `sale_total` with a closure of your own that captures `pence`.

```rust
half_price(999)                                  // 499
sale_total(&[1000, 999, 250], half_price)        // 1124
sale_total(&[1000, 250], |price| price + 100)    // 1250: no price goes up
savings(&[1000, 2000], half_price)               // 1500
money_off(&[1000, 250, 80], 100)                 // 1050: the 80 goes to 0
```

The starter compiles with two warnings, "unused variable: `rule`", until you use `rule` in those bodies. Passing `rule` on to another function moves it, as with any other value. Use it again after that and you get E0382, "use of moved value: `rule`".

<!-- stage: stretch1 -->
The till also runs rules that change something as they go. The tests write one that halves the first two prices it sees:

```rust
let mut seen = 0;
let receipt = ring_up(&[1000, 800, 600, 400], |price| {
    seen += 1;
    if seen <= 2 { half_price(price) } else { price }
});
// receipt is [500, 400, 600, 400], and seen is 4
```

That closure changes `seen`, a variable it captured, so it captures it by mutable borrow. It isn't `Fn` any more: `Fn` closures can be called through a shared reference, any number of times, even from two places at once, so they may only read what they captured. A closure that changes its captures is `FnMut`. Write a function that takes one:

```rust
pub fn ring_up(prices: &[u32], mut rule: impl FnMut(u32) -> u32) -> Vec<u32>
```

- `ring_up` runs each price through the rule in basket order, and returns the prices charged, in the same order. As before, a rule never puts a price up.

The parameter needs `mut`, because calling an `FnMut` changes it. Leave `mut` off and you get E0596, "cannot borrow `rule` as mutable, as it is not declared as mutable". Give the parameter `impl Fn` instead and the closure that counts fails with E0594, "cannot assign to `seen`, as it is a captured variable in a `Fn` closure".

`impl FnMut` accepts more than `impl Fn` did, not less: every `Fn` closure is also `FnMut`, so `ring_up(&prices, half_price)` still works.

Then write a rule of your own that counts:

```rust
pub fn three_for_two(prices: &[u32]) -> Vec<u32>
```

- Every third item rung up is free: the 3rd, the 6th, and so on. Write it by calling `ring_up` with a closure that keeps count in a variable it captured.

```rust
ring_up(&[1000, 999, 250], half_price)            // [500, 499, 125]
three_for_two(&[300, 200, 500, 100, 400, 600])    // [300, 200, 0, 100, 400, 0]
```

The borrow rules you know from Level 2 apply to captures. While a closure that changes your counter still has a call to come, it holds a mutable borrow of the counter, and nothing else can use it. If you store the closure in a variable and read the counter before passing it on, you get E0503, "cannot use `scanned` because it was mutably borrowed", or E0502, "cannot borrow `scanned` as immutable because it is also borrowed as mutable", if the read is a `println!`, with your counter's name in place of `scanned`. Once the closure has been used for the last time, the counter is yours again; that's why the test can check `seen` after `ring_up` returns.

<!-- stage: stretch2 -->
A voucher takes money off the whole basket, and it's handed in when it's used. Add this struct, with this derive line:

```rust
#[derive(Debug, PartialEq)]
pub struct Voucher {
    pub code: String,
    pub pence: u32,
}

impl Voucher {
    pub fn new(code: &str, pence: u32) -> Voucher
    pub fn redeem(self) -> u32
}
```

`redeem` takes `self`, not `&self`: it gives back the voucher's value, and the voucher is gone. The tests write rules that redeem a voucher they captured:

```rust
let voucher = Voucher::new("SPRING5", 500);
checkout(&[2000], |total| total.saturating_sub(voucher.redeem()))    // 1500
```

That closure moves `voucher` out of itself when it runs, so it can only run once. A closure that moves out of what it captured is `FnOnce`, and only `FnOnce`. The three traits fit inside each other:

- every closure is `FnOnce`: it can be called at least once
- one that doesn't move anything out of its captures is also `FnMut`
- one that doesn't change its captures either is also `Fn`

So a parameter typed `impl FnOnce` accepts every closure, and `impl Fn` accepts the fewest. Which traits a closure has is decided by what its body does with what it captured.

```rust
pub fn checkout(prices: &[u32], voucher: impl FnOnce(u32) -> u32) -> u32
```

- `checkout` adds up the basket at marked prices, then runs the voucher rule once, on the whole total. A rule never puts the total up.

With `impl FnMut` or `impl Fn` here, the tests' closures that redeem a voucher fail with E0507, "cannot move out of `voucher`, a captured variable in an `FnMut` closure", and passing one of `with_voucher`'s rules, below, fails with E0277, "expected an `FnMut(u32)` closure, found `impl FnOnce(u32) -> u32`". Inside `checkout`, call `voucher` once only: a second call fails with E0382, "use of moved value: `voucher`", and the note "`FnOnce` closures can only be called once". Keep the result in a variable if you need it twice.

Then a function that makes a voucher rule. Most vouchers have a minimum spend: £5 off when you spend £20.

```rust
pub fn with_voucher(voucher: Voucher, min_spend: u32) -> impl FnOnce(u32) -> u32 {
    // the closure goes here, as the function's last expression
}
```

`impl FnOnce(u32) -> u32` in the return type means "I return some type that implements this, and I'm not saying which", which is how you return a closure whose type has no name.

- The rule redeems the voucher against a total of at least `min_spend`, taking its value off, but not below zero. A smaller total is left as it is.

```rust
checkout(&[1500, 1000], with_voucher(Voucher::new("SAVE5", 500), 2000))   // 2000
checkout(&[1500, 499], with_voucher(Voucher::new("SAVE5", 500), 2000))    // 1999
```

Your closure reads `min_spend`, so it borrows it. But `min_spend` belongs to `with_voucher` and is gone when the function returns, while the closure lives on in the caller. The compiler stops you with E0373, "closure may outlive the current function, but it borrows `min_spend`, which is owned by the current function". The fix is the `move` keyword before the bars, `move |total| ...`, which makes the closure take everything it captures by value: it gets its own copy of `min_spend`, and the voucher moves in with it. This stage checks that `src/lib.rs` uses `move`.

<!-- stage: stretch3 -->
The store wants to set up its offers once and use them all day. Write two functions that make rules:

```rust
pub fn percent_off(percent: u32) -> impl Fn(u32) -> u32
pub fn both(first: impl Fn(u32) -> u32, second: impl Fn(u32) -> u32) -> impl Fn(u32) -> u32
```

- `percent_off` makes a rule that takes `percent` per cent off a price, rounding the discount down: 20% off 999 is 800, because 20% of 999 is 199.8 and 199 comes off. 100 per cent or more takes everything off.
- `both` makes a rule that applies `first`, then `second` to what `first` gave back.

```rust
let tenth_off = percent_off(10);
tenth_off(1000)                                                // 900
tenth_off(2000)                                                // 1800: same rule, used again
sale_total(&[1000, 2000], percent_off(25))                     // 2250
both(percent_off(50), |price| price.saturating_sub(100))(1000) // 400
both(|price| price.saturating_sub(100), percent_off(50))(1000) // 450
```

These rules are used again and again, so they return `impl Fn`, not `impl FnOnce`. If `percent_off` returns `impl FnOnce`, passing its rule to `sale_total` fails with E0277, "expected an `Fn(u32)` closure, found `impl FnOnce(u32) -> u32`": the return type is all the caller knows about the closure.

Both functions return a closure that reads values owned by the function, so both need `move`, or you'll get E0373 again, for `percent`, or for `first` and `second`. In `both`, the closure captures the two rules it was given. For the closure `both` returns to be `Fn`, `first` and `second` have to be `Fn` too: as `impl FnOnce` parameters, calling them would move them out of the closure, and you get E0507, "cannot move out of `second`, a captured variable in an `Fn` closure", and the same for `first`.

Each `impl Fn` parameter is a type parameter of its own, so `first` and `second` can be different closures, or a closure and a plain function. Written with one type parameter, `both<F: Fn(u32) -> u32>(first: F, second: F)`, both arguments must be the same type, and the tests fail with E0308, "mismatched types", "expected opaque type, found closure".
