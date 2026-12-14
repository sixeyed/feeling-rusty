Pressed, the juice bar on Wharf Lane, is replacing its paper stamp cards with a small library that every till in the shop will use. This time the tests come first: each stage gives you the rules in words, you write them down as tests, watch the tests fail, and only then write the code that makes them pass. So the stages check your tests as well as your code.

<!-- stage: core -->
Writing the test before the code is called test-driven development, and it goes round a loop that's usually put in three words: **red**, write a test for the next rule and watch it fail; **green**, write just enough code to make it pass; **refactor**, tidy the code while the tests keep you honest. Watching the test fail first matters more than it sounds. A test you've only ever seen pass might be testing nothing at all; one you've seen fail, and then pass because of the code you wrote, has proved it checks that code.

The starter has the card's types, and one rule that isn't written yet:

```rust
pub const STAMPS_TO_FILL: u32 = 9;

pub enum Price {
    Paid,
    Free,
}

impl Card {
    pub fn new() -> Card
    pub fn stamps(&self) -> u32
    pub fn buy(&mut self) -> Price
}
```

`buy` records one drink bought with the card. In the starter it returns `Price::Paid` every time and never puts a stamp on the card. That's deliberately wrong rather than a `todo!()`, so the code builds and your tests fail on what it does, not on a panic. Here's the rule it should follow:

- A new card has no stamps.
- Every drink the customer pays for puts one stamp on the card.
- When the customer buys a drink while the card holds 9 stamps (`STAMPS_TO_FILL`), that drink is free, and the card goes back to no stamps.
- A free drink earns no stamp. So the 10th, 20th and 30th drinks on a card are free.

**Red.** Before touching `src/lib.rs`, create `tests/stamps.rs` and write tests for the rule, one test for each thing that should be true. It's an integration test file like Signal box's `tests/regression.rs`:

```rust
use l8_loyalty_card::{Card, Price};

#[test]
fn a_name_that_says_what_should_happen() {
    let mut card = Card::new();
    // buy some drinks, then check what they cost and what's on the card
}
```

Run them with `cargo test --test stamps` and read the failures. Those that use `assert_eq!` fail with `` assertion `left == right` failed ``, followed by the `left:` and `right:` values: the starter's wrong answer next to yours. A test that passes on the starter is checking something the starter already does, which is fine for "a new card has no stamps" and a warning sign for anything else.

**Green.** Now write `buy`, and run `cargo test --test stamps` until every test passes. Then run the stage's checks.

The stage has two kinds of check. The first is a `regression` check on your file, shown as two rows: "tests/stamps.rs fails on the original code" runs your tests against the untouched starter, where at least one of them must fail, and "tests/stamps.rs passes on your code" runs them against yours, where all of them must pass. So `tests/stamps.rs` may only use what the starter has: `Card`, `Price`, `STAMPS_TO_FILL`, `new`, `stamps` and `buy`. Keep later stages' tests out of it.

That check proves red, then green. It can't tell a thorough test from a thin one: a single test that buys one drink and checks for a stamp passes it. Your tests are for you. They're the rule written down as code, they tell you when you're done, and they'll tell you if a later stage breaks the rule. Our own tests, in `tests/core.rs`, are the second check, and they check the rule itself, every part of it.

<!-- stage: stretch1 -->
The tills need to make a card with some stamps already on it, and to save a card as text and read it back. Here's what to add:

```rust
impl Card {
    pub fn with_stamps(stamps: u32) -> Card
}

impl fmt::Display for Card        // "4/9"
impl FromStr for Card {           // reads back what Display writes
    type Err = ParseCardError;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseCardError {
    NotACard,
    TooManyStamps(u32),
}
// with Display, and std::error::Error
```

- `Card::with_stamps(4)` is a card with 4 stamps on it. More than 9 is a bug in the till's own code, not something a customer did, so, as in Signal box, it panics: `Card::with_stamps(10)` panics with the message `a card holds at most 9 stamps, not 10`.
- A card shows as its stamps out of 9: `Card::with_stamps(4).to_string()` is `4/9`, and a new card is `0/9`.
- `"7/9".parse::<Card>()` is `Ok` with a card holding 7 stamps. Text comes from outside the program, so a bad card is an error, not a panic: `"12/9"` is `Err(ParseCardError::TooManyStamps(12))`, and anything else that isn't a number followed by `/9`, such as `""`, `"7"`, `"7/10"` or `"-1/9"`, is `Err(ParseCardError::NotACard)`.
- `ParseCardError` shows as `expected stamps out of 9, such as 4/9` for `NotACard`, and `a card holds at most 9 stamps, not 12` for `TooManyStamps(12)`.

As before, the tests come first. Write them in a new file, `tests/card_text.rs`, and this stage asks for three test attributes in it.

**A test that checks a panic's message.** Signal box's tests used `#[should_panic(expected = "...")]`; now write one. The test passes only if it panics, and only if the panic message contains the `expected` text. It needn't be the whole message:

```rust
#[test]
#[should_panic(expected = "index out of bounds")]
fn reading_past_the_end_panics() {
    let tides = vec![2.9, 3.8];
    let _ = tides[2];
}
```

`#[should_panic = "index out of bounds"]` is a shorter way to write the same thing. Leave the text out altogether and any panic at all passes the test, including one from a bug on a different line. When it doesn't panic, the test fails with `note: test did not panic as expected`; when it panics with something else, `note: panic did not contain expected string`, then the panic message and the expected substring.

**A test that returns a `Result`.** A test can return `Result<(), E>` for any error type `E` that implements `Debug`. It passes when it returns `Ok(())` and fails when it returns an `Err`, so `?` works inside it, in place of an `unwrap()` on every line:

```rust
#[test]
fn a_pier_number_reads_from_text() -> Result<(), std::num::ParseIntError> {
    let pier: u32 = "14".parse()?;
    assert_eq!(pier, 14);
    Ok(())
}
```

When one fails, the output is `Error: ` and the error's debug form, such as `Error: NotACard`. You can't put `#[should_panic]` on a test like this: that's the error "functions using `#[should_panic]` must return `()`".

**A test that's skipped, with the reason.** `#[ignore = "why"]` under `#[test]` keeps a test out of an ordinary `cargo test`, which lists it as `ignored` with your reason beside it. `cargo test -- --ignored` runs only the ignored tests, and `cargo test -- --include-ignored` runs everything. An ignored test still has to compile. Pressed's old till wrote cards as `7 stamps`, and nobody has decided whether the new one should read them. Write that test the way it would be if they did (a card from the old till reads back with its stamps), and ignore it with a reason that says why. Then run `cargo test --test card_text -- --ignored` and watch it fail.

Then write the code, until `cargo test --test card_text` passes.

This stage runs our tests in `tests/stretch1.rs`, then yours: "Tests in tests/card_text.rs" fails until the file exists, then builds it and runs it as `cargo test --test card_text` does, so it needs at least one test that isn't ignored, and every test it runs must pass. Your ignored test is skipped there, as it is in any ordinary run, so the check never sees it fail; that's yours to watch with `-- --ignored`. Running the file can't tell which attributes you used, so three more checks read it: a `#[should_panic(expected = ...)]`, with no bare `#[should_panic]` anywhere; a test that returns a `Result` (written `Result<()`, then the error type) and uses `?`; and an `#[ignore = ...]` with its reason, with no bare `#[ignore]` anywhere. There's no `regression` check this time, because a regression check builds your tests against the untouched starter, and the starter has no `with_stamps` and no parsing.

<!-- stage: stretch2 -->
The tills save each card to a file. Add:

```rust
impl Card {
    pub fn save(&self, path: &Path) -> io::Result<()>
    pub fn load(path: &Path) -> io::Result<Card>
}
```

`save` writes the card's text, such as `6/9`, to the file. `load` reads it back, ignoring any whitespace around the text, such as a newline at the end. Text that isn't a card is an `io::Error` of kind `io::ErrorKind::InvalidData`. Tide gauge made one with `io::Error::new(kind, message)`; its second argument can also be an error value, such as a `ParseCardError`, in place of a message. `fs::write(path, text)` and `fs::read_to_string(path)` are in `std::fs`.

Tests for this need a card in a known state and a real directory to save into, and so will other tests. Code that sets up what a test needs is called a fixture, and Tide gauge gave you one: `Scratch`, in `tests/common/mod.rs`. This time you write them, in your own `tests/common/mod.rs`:

```rust
pub fn card_with(stamps: u32) -> Card       // a card with that many stamps on it

pub struct TempDir { /* your fields */ }

impl TempDir {
    pub fn new() -> TempDir                 // makes the directory
    pub fn path(&self) -> &Path             // the directory itself
}

impl Drop for TempDir                       // removes it, and everything in it
```

`TempDir::new()` makes a new, empty directory inside `std::env::temp_dir()`, the system's temporary directory, with a name no other `TempDir` has, even one made at the same moment by a test on another thread, or by another test program. `std::process::id()` gives the running program's id, as a `u32`. `fs::create_dir(path)` makes a directory and `fs::remove_dir_all(path)` removes one with everything in it. When a `TempDir` is dropped, as Ticket barrier's guards were, its directory goes.

**Why `common/mod.rs`.** Cargo compiles every `.rs` file directly inside `tests/` as a test program of its own, but not a `mod.rs` in a directory under it, so `tests/common/mod.rs` is a module that each test file can include with `mod common;`, then use with `use common::{card_with, TempDir};`. The compiler's help for a missing module suggests `tests/common.rs` too. That works, but Cargo then also builds it as a test program with no tests in it, and lists it every time you run `cargo test`.

Each test file that says `mod common;` compiles its own copy of the module, so a file that uses only `card_with` warns about the rest: `` struct `TempDir` is never constructed ``. They're warnings, and the usual answer is `#![allow(dead_code)]` at the top of `tests/common/mod.rs`.

Two of your test files share the helpers. In `tests/card_text.rs`, add `mod common;` and use `card_with` wherever a test needs a card with stamps on it. Then write the saving tests in a new `tests/saved_cards.rs`, each saving into a `TempDir` of its own, before you write `save` and `load`. Don't add `mod common;` to `tests/stamps.rs`: core's regression check copies only that file onto the starter, without your `tests/common`.

Our tests in `tests/stretch2.rs` use your helpers too. Until `tests/common/mod.rs` exists they don't compile: **E0583** "file not found for module `common`". They check that `card_with` and `TempDir` do what's described here, including that the directory has gone once the `TempDir` is dropped, and they check `save` and `load`. Then the stage runs your two files, "Tests in tests/card_text.rs" again, in case adding `mod common;` broke it, and "Tests in tests/saved_cards.rs", each needing at least one test that isn't ignored and all of them passing. Two more checks read those files for `mod common`, since a run can't tell a shared helper from a copy pasted into the file. They look for the line, not for what you use from it.

<!-- stage: stretch3 -->
An office down the lane orders its drinks by the round. Add:

```rust
impl Card {
    pub fn buy_round(&mut self, drinks: u32) -> u32
}
```

`buy_round` records `drinks` drinks bought together with the card and returns how many of them were free. It must come out exactly as buying them one at a time would, stamps and all: with 4 stamps on the card, a round of 23 has 2 free drinks and leaves 7 stamps.

Work it out in a helper that isn't part of the card's API:

```rust
fn free_drinks_in(stamps: u32, drinks: u32) -> (u32, u32)
```

For a card holding `stamps` and a round of `drinks`, it returns how many of the drinks are free and how many stamps the card has afterwards. Use arithmetic, not a loop, and make it right for every `u32`, `u32::MAX` drinks included: add the stamps to that and the test panics with `attempt to add with overflow`. Keep it private, with no `pub`: it's a detail of how `buy_round` works.

So where do its tests go? A file in `tests/` is a separate crate that uses your library from outside, so it can't see `free_drinks_in` at all. A unit test, in a `#[cfg(test)] mod tests` at the bottom of `src/lib.rs` with `use super::*;`, sits beside the code and sees private items, as in Signal box. The usual split: `tests/` checks public behaviour the way a caller uses it, and unit tests check the private pieces and their edge cases, which are easier to reach on a small function than through the whole API. Our tests in `tests/stretch3.rs` check `buy_round` from outside. One of them buys a round of `u32::MAX` drinks on a thread of its own and fails if there's no answer within two seconds: arithmetic answers in microseconds, while a loop over four billion drinks takes far longer, and fails with `was still going after 2 seconds`. Write unit tests for `free_drinks_in` first, then the function.

Two ways to run less, or see more:

- `cargo test full_card` runs only the tests whose names contain `full_card`, in every test target: our `a_round_on_a_full_card_starts_with_a_free_drink` in `tests/stretch3.rs`, and a unit test of yours such as `tests::the_drink_after_a_full_card_is_free`, since a unit test's name starts with its module's path. `cargo test --lib` runs only the unit tests.
- A passing test's printed output is hidden. Put a `println!` in a test and run `cargo test full_card -- --nocapture` to see it as the test runs. Rust 1.100 lists this flag as `--no-capture` in `cargo test -- --help`, and accepts both spellings.

This stage runs our tests in `tests/stretch3.rs`; a `unit` check, which runs `cargo test --lib` and needs at least one unit test, all passing; and a check that `src/lib.rs` has `fn free_drinks_in` and no `pub fn free_drinks_in`.
