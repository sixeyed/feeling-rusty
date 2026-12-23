<!-- stage: core -->
The plan is one array, and the two numbers in its type say how big it is:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan<const ROWS: usize, const SEATS: usize> {
    seats: [[Seat; SEATS]; ROWS],
}

impl<const ROWS: usize, const SEATS: usize> Plan<ROWS, SEATS> {
    pub fn new() -> Self {
        let mut seats = [[Seat { number: 0, booked: false }; SEATS]; ROWS];
        for row in &mut seats {
            for (index, seat) in row.iter_mut().enumerate() {
                seat.number = index + 1;
            }
        }
        Plan { seats }
    }

    pub fn grid(&self) -> &[[Seat; SEATS]; ROWS] {
        &self.seats
    }

    pub fn seat(&self, row: usize, number: usize) -> Option<Seat> {
        let row = self.seats.get(row.checked_sub(1)?)?;
        row.get(number.checked_sub(1)?).copied()
    }

    pub fn book(&mut self, row: usize, number: usize) -> Result<(), BookingError> {
        let seat = row
            .checked_sub(1)
            .and_then(|row| self.seats.get_mut(row))
            .and_then(|seats| seats.get_mut(number.checked_sub(1)?))
            .ok_or(BookingError::NoSuchSeat)?;
        if seat.booked {
            return Err(BookingError::AlreadyBooked);
        }
        seat.booked = true;
        Ok(())
    }

    pub fn free_seats(&self) -> usize {
        self.seats.iter().flatten().filter(|seat| !seat.booked).count()
    }

    pub fn merge(&mut self, other: &Plan<ROWS, SEATS>) {
        for (mine, theirs) in self.seats.iter_mut().zip(&other.seats) {
            for (seat, sold) in mine.iter_mut().zip(theirs) {
                seat.booked |= sold.booked;
            }
        }
    }
}
```

What the const parameters buy is in what's missing. There's no `rows` field to keep in step with the data, no check in `merge` that the two plans are the same shape, and no allocation: a `Plan<6, 10>` is sixty seats laid out in a row in memory, wherever the plan lives. `merge` has no mismatch to handle because a mismatch doesn't compile. `std::array::from_fn(|i| Seat { number: i + 1, booked: false })` is another good way to build a row.

The ones-based numbers are the part to be careful with. `row - 1` on a `usize` row of 0 panics in a debug build and wraps in a release build, so `checked_sub` makes "row 0" one more way of not finding a seat, and `get` covers the far end. `?` works on an `Option` inside a function that returns one, which keeps `seat` to two lines.

A `Vec<Vec<Seat>>` would do the same job with the size known only at run time: every plan would be one type, two plans of different venues could be merged by mistake, and it couldn't be `Copy`. Const generics are the right tool when the size is fixed when the code is written, as a venue's is; when it comes from a file or a user, a `Vec` is.

<!-- stage: stretch1 -->
The core's `new` used `for` loops, which a `const fn` can't, so they become `while` loops over counters:

```rust
pub const fn new() -> Self {
    let mut seats = [[Seat { number: 0, booked: false }; SEATS]; ROWS];
    let mut row = 0;
    while row < ROWS {
        let mut seat = 0;
        while seat < SEATS {
            seats[row][seat].number = seat + 1;
            seat += 1;
        }
        row += 1;
    }
    Plan { seats }
}

pub const fn capacity() -> usize {
    ROWS * SEATS
}

pub const fn band(row: usize) -> Band {
    let third = ROWS / 3;
    if row <= third {
        Band::Front
    } else if row > ROWS - third {
        Band::Back
    } else {
        Band::Middle
    }
}

pub const fn seats_in_band(band: Band) -> usize {
    let third = ROWS / 3;
    let rows = match band {
        Band::Front | Band::Back => third,
        Band::Middle => ROWS - 2 * third,
    };
    rows * SEATS
}

pub const fn full_house() -> u32 {
    let mut pence = 0;
    let mut row = 1;
    while row <= ROWS {
        pence += Self::band(row).price() * SEATS as u32;
        row += 1;
    }
    pence
}
```

`Band::price` is a `match` in a `const fn` on `Band`'s own `impl`.

A `for` loop is a call to `IntoIterator::into_iter` and then `Iterator::next`, and trait methods can't run at compile time on stable Rust yet: rustc 1.100 says "`Iterator` is not yet stable as a const trait" beside the error. The same rule stops `==` on `Band`, since the derived `PartialEq` is a trait impl, which is why `seats_in_band` matches on the band rather than comparing it. Work on const traits is under way on nightly, so this list will shrink; the Reference's page on constant evaluation lists what's allowed today.

`const fn` doesn't mean "always run at compile time". `Plan::<7, 10>::full_house()` in an ordinary `assert_eq!` runs when the test runs, like any other call. It runs in the compiler only where a value is needed before the program exists: the `const` items and array lengths in the tests. That's also why `capacity` and the rest are called on the type, with no `self`: a `const` can't borrow a plan that only exists at run time, but it can ask the type.

A `const fn` that panics while it's being evaluated is a compile error, so an overflow in `full_house` for an enormous venue would be caught at build time, in the `const` that asked for it.

<!-- stage: stretch2 -->
The default goes on the definition, and the trait's one impl covers every length of row:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan<const ROWS: usize, const SEATS: usize = 12> {
    seats: [[Seat; SEATS]; ROWS],
}

pub trait SeatRow {
    fn free_seats(&self) -> usize;
    fn find_block<const K: usize>(&self) -> Option<usize>;
}

impl<const N: usize> SeatRow for [Seat; N] {
    fn free_seats(&self) -> usize {
        self.iter().filter(|seat| !seat.booked).count()
    }

    fn find_block<const K: usize>(&self) -> Option<usize> {
        const { assert!(K >= 1 && K <= N, "a block must have 1 to N seats") };
        self.windows(K)
            .position(|block| block.iter().all(|seat| !seat.booked))
            .map(|start| start + 1)
    }
}
```

`Plan::free_seats` can now be `self.seats.iter().map(|row| row.free_seats()).sum()`, with the trait in scope.

The default is used only where a type is named without that argument, `Plan<8>` in an annotation or `Plan::<8>::capacity()`. In an expression such as `Plan::new()` with nothing to go on, the compiler doesn't fall back on it: it needs an annotation, as with any generic.

The `const` block is the interesting line. `windows(0)` panics while the program runs, and `windows(9)` on a row of eight finds nothing, so without the check a party of nine would quietly be told there's no room. With it, the mistake can't be built. A `const` item written inside `find_block` can't do this: it can't see `K`, and **E0401** "can't use generic parameters from outer item" is what you'd get. An inline `const` block can, because it's filled in for each `K` and `N` the code is used with, and that's also why `cargo check`, which stops before that step, doesn't see the failure. The Reference notes that a `const` block in code that never runs may or may not be evaluated, so the check belongs on the path every call takes.

Implementing `SeatRow` for `[Seat]` instead would read more simply and accept any slice, but it loses `N`, and with it the compile-time check: the length of a slice is only known when the program runs.

<!-- stage: stretch3 -->
The bound says the picker works for a borrow of any length:

```rust
pub fn book_with<F>(&mut self, pick: F) -> usize
where
    F: for<'a> Fn(&'a [Seat; SEATS]) -> &'a Seat,
{
    let mut booked = 0;
    for row in &mut self.seats {
        let number = pick(row).number;
        if let Some(seat) = number.checked_sub(1).and_then(|i| row.get_mut(i)) {
            if !seat.booked {
                seat.booked = true;
                booked += 1;
            }
        }
    }
    booked
}
```

`pick(row)` lends the row as `&[Seat; SEATS]` for just that line, reborrowed from the `&mut`, and `.number` copies a `usize` out, so the shared borrow is over before `get_mut` takes the row mutably. With `for<'a>`, the compiler checks the picker once for every possible `'a`, and so it can pick the shortest one at each call.

The version with `'a` on the method says something different: one lifetime, picked by whoever calls `book_with`, which lasts longer than the call. Every row handed to `pick` then has to stay borrowed for all of it, and the method can never book anything. That's the error the stage started from. Higher-ranked bounds show up wherever a function lends a closure something of its own, whether that's a row of its data or a local it made, rather than something the caller gave it.

Most of the time you don't write `for<'a>`, because `Fn(&[Seat; SEATS]) -> &Seat` means exactly the same; the Reference's lifetime elision page expands `dyn Fn(&str) -> &str` to `dyn for<'a> Fn(&'a str) -> &'a str`. You do need it where elision can't say what you mean, such as a picker taking two references and returning one of them, or a bound that isn't on a `Fn` trait at all, like `where for<'a> &'a T: IntoIterator<Item = &'a Seat>`.

A closure in a `let` is the one trap. Its signature is inferred where it's written, before it meets the bound, and rustc gives its returned reference a lifetime of its own, unrelated to the row's. Passing the closure straight in, or writing a `fn`, which is always higher-ranked over its elided lifetimes, avoids that.
