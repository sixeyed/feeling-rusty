The Mayfly Players are a touring theatre company: a village hall one week, a studio the next, a converted chapel after that. The box office keeps a seating plan for every venue, and a plan for a hall of six rows of ten is no use in a studio of four rows of six. Over four stages you'll put each venue's size into the type of its plan, have the compiler work out capacities and takings before the program runs, write code that works for rows of any length, and write a method that takes any rule for picking a seat.

**The crate.** A library with no dependencies, edition 2021, and `#![forbid(unsafe_code)]` at the top of `src/lib.rs`: nothing in this challenge needs `unsafe`. The starter has the core's types in `src/lib.rs`; everything a later stage adds goes in the crate too, where you like, as long as the tests can import it from the crate's root. Rows and seats count from 1, as they do on a ticket: row 1 is the front row, and seat 1 is at the left end of each row.

<!-- stage: core -->
**Const generics.** A generic parameter can be a value as well as a type. `const N: usize` in the angle brackets makes `N` a number that's part of the type, and you can use it anywhere a constant would go, such as an array's length:

```rust
pub struct Shelf<const SLOTS: usize> {
    books: [Option<&'static str>; SLOTS],
}

impl<const SLOTS: usize> Shelf<SLOTS> {
    pub fn new() -> Self {
        Shelf { books: [None; SLOTS] }
    }

    pub fn slots(&self) -> usize {
        SLOTS
    }
}

let short: Shelf<3> = Shelf::new();
let long = Shelf::<40>::new();
```

`Shelf<3>` and `Shelf<40>` are two different types, as different as `Vec<u8>` and `Vec<String>`. The length lives in the type, so it takes no space in the value and can't be got wrong at run time. `[value; LEN]` makes an array of `LEN` copies of `value`, which needs the value's type to be `Copy` (or the value to be a constant).

The starter's `src/lib.rs` has the core's types, with `todo!` bodies:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub number: usize,    // counting from 1 at the left of the row
    pub booked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookingError {
    NoSuchSeat,
    AlreadyBooked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan<const ROWS: usize, const SEATS: usize> { /* yours */ }

impl<const ROWS: usize, const SEATS: usize> Plan<ROWS, SEATS> {
    pub fn new() -> Self
    pub fn grid(&self) -> &[[Seat; SEATS]; ROWS]
    pub fn seat(&self, row: usize, number: usize) -> Option<Seat>
    pub fn book(&mut self, row: usize, number: usize) -> Result<(), BookingError>
    pub fn free_seats(&self) -> usize
    pub fn merge(&mut self, other: &Plan<ROWS, SEATS>)
}
```

- The plan's one field holds the seats as `[[Seat; SEATS]; ROWS]`: `ROWS` rows, each an array of `SEATS` seats.
- `new` makes a plan with every seat free, and in every row the seats numbered 1 to `SEATS` from the left.
- `grid` lends out the seats, front row first: row 2, seat 3 is `grid()[1][2]`.
- `seat(row, number)` gives a copy of that seat, or `None` if the plan hasn't got one: row 0, seat 0, and anything past the last row or the end of a row are all `None`.
- `book(row, number)` sells a free seat. It's `Err(BookingError::NoSuchSeat)` for a seat the plan hasn't got and `Err(BookingError::AlreadyBooked)` for one that's sold.
- `free_seats` counts the seats not yet sold.
- `merge` books every seat that's booked in `other`, which is a plan of the same venue: the box office's sales merged with the website's. It leaves `other` as it was.

```rust
let mut studio: Plan<4, 6> = Plan::new();
studio.book(2, 3)?;
assert_eq!(studio.seat(2, 3), Some(Seat { number: 3, booked: true }));
assert_eq!(studio.free_seats(), 23);
```

**Different sizes, different types.** Because `merge` takes a `&Plan<ROWS, SEATS>`, merging the hall's plan into the studio's can't compile:

```
error[E0308]: mismatched types
   |
   |     studio.merge(&hall);
   |            ----- ^^^^^ expected `4`, found `6`
   |
   = note: expected reference `&Plan<4, 6>`
              found reference `&Plan<6, 10>`
```

No test can check for a compile error, so none tries; this one is yours to try.

**Plain data.** The plan derives `Copy`, so a copy is taken whenever one is assigned, and one of the tests keeps a copy from before a booking and checks it hasn't changed. An array of `Copy` seats is `Copy`, but a `Vec` isn't: a plan that keeps its seats in a `Vec` stops the derive with **E0204** "the trait `Copy` cannot be implemented for this type", and taking `Copy` off the derive stops that test from building, with **E0382** "borrow of moved value: `plan`". The size is meant to be in the type, and an array is how it gets there.

On the starter, every test fails with a message such as "not yet implemented: make a plan of 3 rows of 4 free seats".

<!-- stage: stretch1 -->
**Const functions.** A `const fn` is a function the compiler can run while it compiles, so its answer can be used where Rust needs a value before the program runs: a `const`, a `static`, or an array's length. Called anywhere else, it's an ordinary function.

```rust
pub const fn minutes(hours: u32) -> u32 {
    hours * 60
}

const INTERVAL: u32 = minutes(1) / 4;
let slots = [0u8; minutes(3) as usize];
```

The body of a `const fn` is limited to what the compiler can work out. These were checked on rustc 1.100:

- **Allowed:** arithmetic, comparisons and casts on numbers, `bool` and `char` (floating point too); `if`, `match`, `matches!`, `while` and `loop`; `let mut` locals, assignment, `&mut` borrows of locals; indexing and `.len()` on arrays and slices; constructing structs, enums and arrays; calling other `const fn`s, including ones with generic parameters; `panic!` and `assert!` with a plain string message.
- **Not allowed:** `for` loops, which use the `Iterator` trait: "cannot use `for` loop on `std::ops::Range<usize>` in constant functions" (**E0658** for a range, **E0015** for most other things, such as `&mut [[Seat; SEATS]; ROWS]`). Iterator methods such as `.iter()`: "`core::slice::<impl [T]>::iter` is not yet stable as a const fn". Calling a trait's method, including the `==` that `#[derive(PartialEq)]` gives you: **E0015** "cannot call non-const operator in constant functions"; `.clone()` is the same error. `std::array::from_fn`: **E0658** "cannot call conditionally-const function `std::array::from_fn::<...>` in constant functions". Anything that allocates, such as `Vec::push`, and closures. A `panic!` or `assert!` message with `{}` in it: **E0015** "cannot call non-const formatting macro in constant functions".
- A trait's methods can't be `const` at all: **E0379** "functions in traits cannot be declared const". So `const fn`s here are inherent: in an `impl` block of the type's own.

Add these, all `const fn`:

```rust
impl<const ROWS: usize, const SEATS: usize> Plan<ROWS, SEATS> {
    pub const fn new() -> Self                     // the core's new, made const
    pub const fn capacity() -> usize
    pub const fn band(row: usize) -> Band
    pub const fn seats_in_band(band: Band) -> usize
    pub const fn full_house() -> u32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    Front,
    Middle,
    Back,
}

impl Band {
    pub const fn price(self) -> u32
}
```

- `new` is the same plan as before, now made at compile time.
- `capacity` is the number of seats in a plan of this size. It and the rest take no `self`: they're about the size, so they're called on the type, `Plan::<6, 10>::capacity()`.
- `band(row)` is the price band row `row` is sold in, counting rows from 1. A third of the rows, rounded down, are `Front`; the same number at the back are `Back`; the rest are `Middle`. Six rows are two of each; seven are two, three and two; one or two rows are all `Middle`.
- `price` is a seat's price in pence: 3200 at the front, 2400 in the middle, 1600 at the back.
- `seats_in_band` is how many seats are sold in that band.
- `full_house` is what the plan takes, in pence, when every seat is sold.

```rust
const HALL_FULL_HOUSE: u32 = Plan::<6, 10>::full_house();    // 144_000
let front = [0u8; Plan::<7, 10>::seats_in_band(Band::Front)]; // 20 long
```

The tests use your functions like that, in `const` items and array lengths, so a function that isn't `const` stops the test file from building, with errors such as **E0015** "cannot call non-const associated function `Plan::<6, 10>::capacity` in constants" (an array length counts as a constant too). That's the expected failure until every one is a `const fn`. If your core `new` used a `for` loop or `std::array::from_fn`, making it `const` is where you'll meet the errors above.

<!-- stage: stretch2 -->
**A default for a const parameter.** Most venues on the tour have rows of twelve. A const parameter can have a default, written in the struct's definition, and the type can then be named without it:

```rust
pub struct Rack<const HOOKS: usize = 8> { /* ... */ }

let usual: Rack = Rack::new();      // Rack<8>
let big: Rack<20> = Rack::new();
```

A default goes only on the type's definition (on an `impl` block it's "defaults for generic parameters are not allowed here"), and a parameter with a default comes after the ones without ("generic parameters with a default must be trailing"). Give `Plan`'s `SEATS` a default of 12, so that `Plan<8>` is `Plan<8, 12>`. Without the default, `Plan<8>` in the tests is **E0107** "struct takes 2 generic arguments but 1 generic argument was supplied".

**Generic over any length.** An `impl` block can be generic over a const parameter too, and that's how one implementation of a trait covers arrays of every length:

```rust
pub trait Total {
    fn total(&self) -> u32;
}

impl<const N: usize> Total for [u32; N] {
    fn total(&self) -> u32 {
        self.iter().sum()
    }
}
```

Write this trait, and implement it with one `impl<const N: usize>` for `[Seat; N]`, a row of any length:

```rust
pub trait SeatRow {
    fn free_seats(&self) -> usize;
    fn find_block<const K: usize>(&self) -> Option<usize>;
}
```

- `free_seats` counts the row's free seats.
- `find_block::<K>()` looks for `K` free seats side by side, for a party who want to sit together. It gives the number of the first seat of the leftmost such block, or `None` if there isn't one. In a row of eight with seats 1 and 4 sold, `find_block::<2>()` is `Some(2)` and `find_block::<3>()` is `Some(5)`.

**A check when the code compiles.** A block of no seats, or of more seats than the row has, is a mistake in the calling code, and both numbers are in the types, so the compiler can catch it. An inline `const { ... }` block is worked out at compile time, and unlike a `const` item it can use the generic parameters around it:

```rust
fn split<const PARTS: usize>(total: u32) -> [u32; PARTS] {
    const { assert!(PARTS > 0, "split into at least one part") };
    [total / PARTS as u32; PARTS]
}
```

Put a `const { assert!(..) }` at the start of `find_block` that fails unless `K` is at least 1 and no more than `N`. The rules for a `const fn` apply inside it, so its message is a plain string. A call such as `row.find_block::<9>()` on a row of eight then stops the build, with **E0080** "evaluation panicked: " and your message, and a note naming the call: "the above error was encountered while instantiating `fn <[Seat; 8] as SeatRow>::find_block::<9>`". The check runs when the generic function is filled in for particular numbers, so `cargo build` and `cargo test` show the error and `cargo check` doesn't.

What the tests read:

- One test sends rows of 3, 12 and 40 seats through a generic helper, `fn free_in<R: SeatRow>(row: &R)`, which needs `[Seat; N]` itself to implement the trait. An impl for slices, `impl SeatRow for [Seat]`, works on arrays through a method call but not through that bound: **E0277** "the trait bound `[Seat; 3]: SeatRow` is not satisfied".
- No test can make a build fail, so one test reads the `.rs` files under `src/` as text, with `//` comments and all spacing removed, and looks for a `const { assert!(` block. Write it with a plain `assert!`: `std::assert!`, or `if` with `panic!` inside the `const` block, does the same job but isn't what the test looks for. An `assert!` without `const` around it would check the same numbers while the program runs, and that test fails, saying what's missing. The test can't tell which condition you assert, so asserting the right one is taught, not checked.
- The tests build their rows with a helper, `row::<N>(&[...])`, which takes a fresh plan's first row and books the seats whose numbers it's given.

<!-- stage: stretch3 -->
**A picker for any row.** Ushers each have their own rule: the seat nearest the aisle, the middle of the row, the first free seat from the left. Write a method that takes any such rule as a closure, asks it for one seat in each row, and books that seat:

```rust
impl<const ROWS: usize, const SEATS: usize> Plan<ROWS, SEATS> {
    pub fn book_with<F>(&mut self, pick: F) -> usize
    where
        F: for<'a> Fn(&'a [Seat; SEATS]) -> &'a Seat,
}
```

- `book_with` goes through the rows from the front, calls `pick` with each row, and books the seat it chose, the one with that `number` in that row, if it's free. A chosen seat that's sold already is left as it is.
- It gives back how many seats it booked.
- The picker gives back a reference to one of the row's own seats.

```rust
let booked = plan.book_with(|row| &row[0]);   // seat 1 in every row
```

**Why `for<'a>`.** `pick` borrows a row and gives back a reference into that row, so the answer's lifetime is the row's, whatever that is. Try saying so with a lifetime parameter on the method:

```rust
pub fn book_with<'a, F>(&mut self, pick: F) -> usize
where
    F: Fn(&'a [Seat; SEATS]) -> &'a Seat,
```

That bound promises to call `pick` only with rows borrowed for `'a`, and `'a` is chosen by the caller, so it lasts at least as long as the whole call to `book_with`. With a body that calls `pick(&self.seats[row])` and then books the seat, rustc 1.100 says:

```
error: lifetime may not live long enough
    |
    |     pub fn book_with<'a, F>(&mut self, pick: F) -> usize
    |                      --     - let's call the lifetime of this reference `'1`
    |                      |
    |                      lifetime `'a` defined here
...
    |             let number = pick(&self.seats[row]).number;
    |                          ^^^^^^^^^^^^^^^^^^^^^^ argument requires that `'1` must outlive `'a`

error[E0502]: cannot borrow `self.seats[_][_]` as mutable because it is also borrowed as immutable
    |
    |             let number = pick(&self.seats[row]).number;
    |                          ----------------------
    |                          |    |
    |                          |    immutable borrow occurs here
    |                          argument requires that `self.seats[_]` is borrowed for `'a`
    |             let seat = &mut self.seats[row][number - 1];
    |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
```

Writing `&'a mut self` takes the first error away and leaves the second. If your loop goes through `&mut self.seats` and reaches the seat in a closure, such as `.and_then(|i| row.get_mut(i))`, the second error is **E0500** "closure requires unique access to `*row` but it is already borrowed" instead: the same borrow, held for `'a`. What the method needs is a picker that works for a borrow of any length, including one that ends inside the method, and that's a higher-ranked trait bound: `for<'a>` in front of the trait reads "for every lifetime `'a`". The Reference's page on trait bounds has the rule, with a closure called on a local.

`Fn(&[Seat; SEATS]) -> &Seat`, with the lifetimes left out, is the same bound: lifetimes elided in `Fn(..)` are higher-ranked. So the elided form passes too, and the tests can't tell the two apart; this stage asks you to write `for<'a>` so you've seen what the short form means.

The tests pass closures straight to `book_with`, and named functions such as `fn middle_seat<const N: usize>(row: &[Seat; N]) -> &Seat`, one function for plans of two sizes. A picker whose answer isn't tied to its row doesn't build against the tests: with `F: Fn(&[Seat; SEATS]) -> R`, for instance, a closure `|row| &row[0]` is "lifetime may not live long enough ... returning this value requires that `'1` must outlive `'2`", and a picker that gives back a `Seat` by value is **E0308** "expected `Seat`, found `&Seat`".

One thing to know if you write your own tests: a closure kept in a `let` before it's passed in doesn't get its signature from `book_with`'s bound, and rustc gives its return a lifetime of its own, so `let pick = |row: &[Seat; 6]| &row[0];` is "lifetime may not live long enough" there, and passing it is **E0308** "one type is more general than the other". Pass the closure straight in, or write a `fn`.
