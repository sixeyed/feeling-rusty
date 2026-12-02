<!-- stage: core -->
Start with the types, because Rust makes you. A coin is at most 200p, and a `u8` holds 0 to 255, so `u8` is a snug fit for one coin. Three coins can already pass 255, so the total needs something wider; `u32` goes past four billion, which is plenty of pence.

Rust never mixes integer types silently, so `total += coin` won't compile when one side is `u32` and the other `u8`. You convert on purpose. `u32::from(*coin)` only exists for conversions that can't lose anything, which makes it the safe default. `*coin as u32` does the same job here, but `as` will also happily convert in the lossy direction, as you'll see in a later stage.

```rust
const MINUTES_PER_HOUR: u32 = 60;

pub fn coin_total(coins: &[u8]) -> u32 {
    let mut total = 0;
    for coin in coins {
        total += u32::from(*coin);
    }
    total
}

pub fn minutes_bought(pence: u32, pence_per_hour: u32) -> u32 {
    pence * MINUTES_PER_HOUR / pence_per_hour
}

pub fn hours_and_minutes(minutes: u32) -> (u32, u32) {
    (minutes / MINUTES_PER_HOUR, minutes % MINUTES_PER_HOUR)
}
```

`total` has no type written on it. The compiler sees it being returned as a `u32` and works backwards. The `*` in `*coin` is there because looping over a borrowed list hands you a reference to each item, not the item itself.

The trap in `minutes_bought` is the order. Integer division throws the remainder away, so `pence / pence_per_hour * 60` computes `90 / 120` first, gets `0`, and then multiplies nothing by 60. Multiplying first keeps the precision until the last moment, and the single division at the end does the rounding down for free.

`/` and `%` are a pair: one gives how many whole hours fit, the other gives what is left over. The last line of each function has no semicolon and no `return`; the final expression in a function is its value.

Once you've met iterators, `coin_total` shrinks to `coins.iter().map(|&coin| u32::from(coin)).sum()`. The loop is not wrong, just longer.

<!-- stage: stretch1 -->
If you tried `minutes_bought(u32::MAX, 120)` in a test, it panicked with "attempt to multiply with overflow". That is a debug-build check. In a release build the same multiplication silently wraps round and the meter hands out a nonsense amount of time, which is worse. Dividing by zero panics in every build. Neither is good in a machine bolted to a pavement.

The `checked_` family turns both problems into values you can look at. `checked_mul` returns `Option<u32>`: `Some(product)` if it fitted, `None` if it didn't. `checked_div` does the same for a zero divisor.

```rust
pub fn checked_minutes(pence: u32, pence_per_hour: u32) -> Option<u32> {
    match pence.checked_mul(MINUTES_PER_HOUR) {
        Some(pence_minutes) => pence_minutes.checked_div(pence_per_hour),
        None => None,
    }
}
```

`match` forces you to say what happens in both cases, and the compiler complains if you forget one. Notice the `Some` arm doesn't wrap its result in `Some(...)`: `checked_div` already returns an `Option<u32>`, and wrapping it again would give `Option<Option<u32>>`, which doesn't match the return type.

"If it's `None`, give up and return `None`" is so common that Rust has a one-character shorthand, the `?` operator. You'll use it constantly later:

```rust
pence.checked_mul(MINUTES_PER_HOUR)?.checked_div(pence_per_hour)
```

Common mistakes: checking `pence_per_hour == 0` by hand and then still using a plain `*` (the overflow is still there), or checking the *result* for being suspiciously small (by then the damage is done, and in a debug build you never get that far).

A different design would do the sum in a `u64`, where `u32::MAX * 60` fits easily, and only fail if the final answer is too big for a `u32`. That accepts more inputs, at the cost of a wider type. Which is right depends on the hardware; the point is that you choose, rather than finding out in production.

<!-- stage: stretch2 -->
This stage is about going from a wide type to a narrow one, which is where `as` bites. `as` never fails and never panics. When the value doesn't fit, it keeps the low 16 bits and drops the rest: `70_000 as u16` is `4_464`, and `65_536 as u16` is `0`. A driver who pays for seven weeks and gets three days would have a reasonable complaint.

So there are two separate overflow risks: squeezing `bought` into a `u16`, and adding it to `remaining`. Deal with them one at a time.

```rust
pub fn top_up(remaining: u16, bought: u32) -> u16 {
    let bought = u16::try_from(bought).unwrap_or(u16::MAX);
    remaining.saturating_add(bought)
}
```

`u16::try_from` is the honest version of the cast: it gives back a value only if the number fits. `.unwrap_or(u16::MAX)` says what to use when it doesn't. If that feels like too much new machinery, this does exactly the same thing with tools you already have:

```rust
let bought = if bought > u16::MAX as u32 {
    u16::MAX
} else {
    bought as u16
};
```

Here `u16::MAX as u32` is a widening cast, which is always safe, and `bought as u16` is only reached after you've checked it fits. Note that `if` is an expression: it produces the value that `let` binds. The new `bought` shadows the parameter, which is fine because the `u32` version is no longer needed.

`saturating_add` is the third way of handling overflow, after panicking and `checked_`: it clamps at the type's maximum. Use it when "as much as possible" is a sensible answer, as it is for a display. Use `checked_` when the caller needs to know something went wrong.

Two tempting wrong answers: `(remaining as u32 + bought) as u16` still truncates at the end, and can overflow the `u32` on the way; `remaining + bought as u16` has both bugs at once.

<!-- stage: stretch3 -->
Unsigned types can't go below zero, so `paid_minutes - elapsed_minutes` on two `u16` values panics in a debug build the moment a car overstays, and wraps to a huge positive number in release. The fix is to move to a signed type *before* subtracting. Every `u16` fits in an `i32` with room to spare, so the conversion is lossless and `i32::from` allows it. `i16` would not do: it only reaches 32,767, half of what a `u16` can hold.

```rust
const FINE_PENCE_PER_MINUTE: u32 = 20;

pub fn balance(paid_minutes: u16, elapsed_minutes: u16) -> i32 {
    i32::from(paid_minutes) - i32::from(elapsed_minutes)
}

pub fn fine_pence(balance: i32) -> u32 {
    if balance >= 0 {
        0
    } else {
        balance.unsigned_abs().saturating_mul(FINE_PENCE_PER_MINUTE)
    }
}
```

`fine_pence` goes the other way, from signed to unsigned, and has two pitfalls. The first is `balance as u32`: for `-15` that gives 4,294,967,281, because `as` reuses the same bits and a negative number's bits read as a very large unsigned one. The second is subtler. An `i32` runs from -2,147,483,648 to 2,147,483,647: there is one more negative value than positive. So `-balance` and `balance.abs()` both overflow for `i32::MIN`, because the answer doesn't exist as an `i32`. `unsigned_abs` returns a `u32`, where it does fit.

You might object that `balance` can never return `i32::MIN`, and you'd be right. But `fine_pence` accepts any `i32`, and a function that is correct for its whole input type is one you never have to think about again.

The multiplication finishes the job: 2,147,483,648 minutes at 20p does not fit in a `u32`, and `saturating_mul` caps it at `u32::MAX`. You have now used all three overflow strategies: let it panic, `checked_` to report it, and `saturating_` to clamp it. There is a fourth, `wrapping_`, for the rare cases where wrap-around is what you actually want, such as hashing.
