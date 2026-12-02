You're writing the software for a coin-operated parking meter. Drivers feed in coins, the meter works out how much time that buys and shows it on a small display. Everything is whole numbers: money in pence, time in minutes. The interesting part is choosing integer types that fit, and deciding what happens when a number doesn't fit.

<!-- stage: core -->
Fill in the three functions in `src/lib.rs`.

```rust
pub fn coin_total(coins: &[u8]) -> u32
pub fn minutes_bought(pence: u32, pence_per_hour: u32) -> u32
pub fn hours_and_minutes(minutes: u32) -> (u32, u32)
```

- `coin_total` adds up the coins that were fed in. Each coin is its value in pence, and the biggest coin is 200p, so one coin fits in a `u8`. The total may not, which is why it comes back as a `u32`. `&[u8]` is a borrowed list of `u8` values, of any length; you can loop over it with `for`.
- `minutes_bought` is how many whole minutes the money buys when one hour costs `pence_per_hour`. Part minutes are rounded down: the meter never gives away time. You can assume the rate is not zero for now.
- `hours_and_minutes` splits a number of minutes into `(hours, leftover_minutes)` for the display.

```rust
coin_total(&[20, 50, 5, 5])   // 80
minutes_bought(100, 120)      // 50
minutes_bought(25, 120)       // 12, not 12.5
hours_and_minutes(135)        // (2, 15)
```

<!-- stage: stretch1 -->
`minutes_bought` has two ways to go wrong: a rate of zero, and an amount so large that the arithmetic overflows a `u32`. Try `minutes_bought(u32::MAX, 120)` in a test to see what Rust does about it.

Add a version that reports the problem instead:

```rust
pub fn checked_minutes(pence: u32, pence_per_hour: u32) -> Option<u32>
```

It returns `Some(minutes)` with the same answer as `minutes_bought` when all is well, and `None` when `pence_per_hour` is zero or when `pence * 60` does not fit in a `u32`. Leave `minutes_bought` as it is.

```rust
checked_minutes(100, 120)        // Some(50)
checked_minutes(100, 0)          // None
checked_minutes(u32::MAX, 120)   // None
```

<!-- stage: stretch2 -->
The meter's display keeps the time remaining in a 16-bit counter, so the most it can hold is `u16::MAX` minutes (about 45 days). Money still arrives as `u32` minutes from the functions you've written.

```rust
pub fn top_up(remaining: u16, bought: u32) -> u16
```

`top_up` adds the newly bought minutes to the time remaining and returns the new value for the display. If the answer would be more than the display can hold, it returns `u16::MAX`. It must never wrap round to a small number, however large `bought` is.

```rust
top_up(30, 45)         // 75
top_up(65_000, 1_000)  // 65_535
top_up(10, 70_000)     // 65_535
```

<!-- stage: stretch3 -->
Traffic wardens want to know how far over time a car is. That needs a number that can go below zero, which none of the types so far can do.

```rust
pub fn balance(paid_minutes: u16, elapsed_minutes: u16) -> i32
pub fn fine_pence(balance: i32) -> u32
```

- `balance` is the minutes paid for minus the minutes the car has been parked: positive while there is time left, negative once the car has overstayed.
- `fine_pence` turns a balance into a fine. A balance of zero or more costs nothing. A negative balance costs 20p for each minute overstayed. It must give a sensible answer for every possible `i32`, including `i32::MIN`: if the fine is too big for a `u32`, return `u32::MAX`.

```rust
balance(60, 45)    // 15
balance(45, 60)    // -15
fine_pence(15)     // 0
fine_pence(-15)    // 300
```
