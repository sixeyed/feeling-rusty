A tool hire shop lends out ladders, drills and vans by the day. They are different things with different details, but the shop asks every one of them the same question: what does it cost? You're writing the library that answers it. At its centre is a trait, `Hire`, which says what it means for something to be hired out.

<!-- stage: core -->
You've been using traits since Level 3 without writing one. `Debug`, `Clone` and `PartialOrd` are traits: each is a named set of methods, and a derive writes them for your type. In Left luggage you asked for them in bounds, as in `T: PartialOrd`, to tell the compiler what `T` had to be able to do. This time the trait belongs to the shop, and you write the code that makes a type implement it.

The starter defines the trait:

```rust
pub trait Hire {
    fn daily_rate(&self) -> u32;
}
```

The method ends in a semicolon, with no body. The trait says that anything that can be hired has a `daily_rate` method with this signature, and leaves each type to supply its own body. A type joins in with an `impl ... for ...` block:

```rust
impl Hire for Ladder {
    fn daily_rate(&self) -> u32 {
        // this type's answer
    }
}
```

Inside the block, `self` is a `Ladder`, so its fields are there to use. There's no `pub` on the method: a trait's methods are as public as the trait itself.

The starter has two structs, `Ladder { pub length_m: u32 }` and `Drill { pub hammer: bool }`. `Ladder` already has its `impl Hire` block, with a `todo!` body. `Drill` has none yet.

- Fill in `Ladder`'s `daily_rate`.
- Write `impl Hire for Drill` yourself, following the shape above. This stage checks that `src/lib.rs` contains `impl Hire for Drill`.

The shop's prices, in whole pounds:

| Item | Price a day |
|---|---|
| ladder up to 3 m | 8 |
| ladder of 4 to 6 m | 12 |
| ladder over 6 m | 18 |
| drill | 9 |
| hammer drill | 14 |

```rust
Ladder { length_m: 5 }.daily_rate()    // 12
Drill { hammer: true }.daily_rate()    // 14
```

This stage's tests only use ladders; the drill's prices are tested at the start of the next stage.

A trait's methods can only be called where the trait is in scope, so the tests start with `use l4_hire_shop::{Hire, Ladder};`. Leave `Hire` out of that line and every call fails with E0599, "no method named `daily_rate` found", and the help line "trait `Hire` which provides `daily_rate` is implemented but not in scope".

One test writes a generic function of its own, `fn rate_of<T: Hire>(item: &T) -> u32`, and passes it ladders. A trait you write works as a bound just like the standard ones.

<!-- stage: stretch1 -->
This stage's first test checks the `impl Hire for Drill` you wrote in core: 9 a day, or 14 for a hammer drill.

The shop's weekly deal: hire anything for a week and pay for five days. Add a second method to the trait, and this time give it a body in the trait itself:

```rust
pub trait Hire {
    fn daily_rate(&self) -> u32;

    fn quote(&self, days: u32) -> u32 {
        // the default: written once, used by every type that doesn't write its own
    }
}
```

A method with a body in the trait is a *default method*. Every type that implements `Hire` gets it without writing anything, and a type can still write its own `quote` in its `impl` block to replace the default.

- `quote` is the price for `days` days. Every full 7 days is charged as 5 days, and any days left over are charged at the daily rate. 9 days is one week plus 2 days, so it costs 7 days' worth.
- Write `quote` once, in the trait. `Ladder` and `Drill` don't write a `quote` of their own: they get the default as they are.

The tests add a type of their own, a `Sander`, whose `impl Hire` only gives `daily_rate`. Its quote has to come from the trait. If you declare `quote` in the trait without a body, every `impl Hire` must write one, and you'll get E0046, "not all trait items implemented, missing: `quote`".

Then add vans. Write this struct, with this derive line:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Van {
    pub seats: u32,
}
```

and implement `Hire` for it. A van is 45 a day with up to 3 seats, and 60 with more. Vans don't get the weekly deal: a van's quote is every day at the daily rate, plus a 25 insurance fee on each hire. Write that as `Van`'s own `quote`, with the same signature as the trait's.

Until `Van` exists the tests fail with E0432, "unresolved import `l4_hire_shop::Van`". With the struct and no `impl Hire for Van`, it's E0599, "no method named `daily_rate` found for struct `Van`".

```rust
Ladder { length_m: 4 }.quote(3)    // 36
Ladder { length_m: 4 }.quote(7)    // 60: five days' worth
Drill { hammer: true }.quote(9)    // 98: a week plus two days, so seven days' worth
Van { seats: 3 }.quote(2)          // 115: two days at 45, plus 25
Van { seats: 3 }.quote(7)          // 340: no weekly deal for vans
```

<!-- stage: stretch2 -->
Now the shop wants invoices, and an invoice needs a name for each item. `{:?}` gives you the derived `Debug` output, which is for programmers. `{}` is for people, and it needs the `std::fmt::Display` trait. `Display` can't be derived: you decide what the text says, so you write the `impl`. Its shape is always this:

```rust
use std::fmt;

impl fmt::Display for Ladder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, /* a format string and its values, as in format! */)
    }
}
```

`f` is where the text goes. `write!` takes the same format string and values as `format!`, but writes them into `f` instead of making a new `String`, and returns the `fmt::Result` that `fmt` has to return, so leave it as the last line with no semicolon. As in `format!`, a variable's name can go straight inside the braces: `write!(f, "{name}")` is the same as `write!(f, "{}", name)`.

Implement `Display` for all three types:

- a ladder displays as its length: `4 m ladder`
- a drill as `drill`, or `hammer drill`
- a van as its seats: `3-seat van`

Once a type implements `Display`, it also has a `to_string` method, without any more code. The tests use both `format!("{}", ...)` and `.to_string()`.

Then write one function that makes an invoice line for anything that can be hired and displayed:

```rust
pub fn invoice<T: Hire + fmt::Display>(item: &T, days: u32) -> String
```

`T: Hire + fmt::Display` is a bound with two traits: `T` must implement both. The line is the item, the days, and the item's quote: `4 m ladder for 3 days: £36`. One day is `1 day`, not `1 days`. Use `quote`, so a van's invoice carries the van's own price.

With only `T: Hire`, the `{}` in your format string fails with E0277, "`T` doesn't implement `std::fmt::Display`": the function promises nothing about displaying `T`. If you miss one of the `impl`s, the tests fail with "`Van` doesn't implement `std::fmt::Display`", or the same for another type.

```rust
invoice(&Ladder { length_m: 4 }, 3)    // "4 m ladder for 3 days: £36"
invoice(&Drill { hammer: false }, 1)   // "drill for 1 day: £9"
invoice(&Van { seats: 3 }, 7)          // "3-seat van for 7 days: £340"
```

The tests invoice their `Sander` too, which displays as `floor sander`. One generic function covers types it has never heard of.

<!-- stage: stretch3 -->
Two more questions from the shop: which of two items is dearer, and what does a whole fleet of items cost?

```rust
pub fn dearer<A, B>(a: &A, b: &B, days: u32) -> String
where
    A: Hire + fmt::Display,
    B: Hire + fmt::Display,
```

`dearer` returns the name, the `Display` text, of whichever item costs more to hire for `days` days, comparing quotes. A tie goes to `a`.

It has two type parameters because the two items can be different types. With one, `dearer<T>(a: &T, b: &T, ...)`, both arguments have to be the same type, and comparing a sander with a van fails with E0308, "mismatched types", "expected `&Sander`, found `&Van`".

The bounds come after the signature, in a `where` clause. `fn f<T: Hire>(item: &T)` and `fn f<T>(item: &T) where T: Hire` mean exactly the same thing; `where` is easier to read once the bounds get long. This stage checks that `src/lib.rs` uses `where`.

Then a fleet: a group of items of one type, a `Fleet<Ladder>` or a `Fleet<Van>`.

```rust
pub struct Fleet<T>    // one private field: items: Vec<T>

impl<T> Fleet<T> {
    pub fn new() -> Self
    pub fn add(&mut self, item: T)
    pub fn count(&self) -> usize
}

impl<T> Fleet<T>
where
    T: Hire,
{
    pub fn total_quote(&self, days: u32) -> u32
    pub fn cheapest(&self) -> Option<&T>
}
```

Two `impl` blocks for one type is fine. The methods in the second can use `Hire`'s methods on the items, because the block's bound promises that `T` has them. The methods in the first don't need anything from `T`, so they work for any `T` at all, and the tests check that by putting `String`s in a fleet.

- `total_quote` is every item's quote for `days` days, added up.
- `cheapest` is the item with the lowest daily rate. A tie goes to the one added first, and an empty fleet gives `None`.

If the bound is on the struct, or on the first block, the `String` test fails with E0277, "the trait bound `String: Hire` is not satisfied". If the second block has no bound, you get E0599, "no method named `quote` found for reference `&T`", and the help suggests the bound.

```rust
dearer(&Ladder { length_m: 4 }, &Drill { hammer: true }, 3)   // "hammer drill": 42 beats 36

let mut ladders = Fleet::new();
ladders.add(Ladder { length_m: 5 });
ladders.add(Ladder { length_m: 3 });
ladders.add(Ladder { length_m: 2 });
ladders.total_quote(2)    // 56: 24 + 16 + 16
ladders.cheapest()        // Some(&Ladder { length_m: 3 })
```

A fleet holds one type. A fleet of ladders and vans together needs a different tool, *trait objects*, which come at Level 5.
