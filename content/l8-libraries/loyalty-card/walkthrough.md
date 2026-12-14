<!-- stage: core -->
The tests came first, one for each line of the rule:

```rust
#[test]
fn the_drink_after_nine_stamps_is_free_and_clears_the_card() {
    let mut card = Card::new();
    for _ in 0..9 {
        assert_eq!(card.buy(), Price::Paid);
    }
    assert_eq!(card.buy(), Price::Free);
    assert_eq!(card.stamps(), 0);
}

#[test]
fn a_free_drink_earns_no_stamp() {
    let mut card = Card::new();
    for _ in 0..10 {
        card.buy();
    }
    assert_eq!(card.buy(), Price::Paid);
    assert_eq!(card.stamps(), 1);
}
```

Then the code they asked for:

```rust
pub fn buy(&mut self) -> Price {
    if self.stamps == STAMPS_TO_FILL {
        self.stamps = 0;
        Price::Free
    } else {
        self.stamps += 1;
        Price::Paid
    }
}
```

The order is the lesson. Written first, each test is a sentence of the rule in a form the computer can check, and writing it makes you decide things the words left open: is the free drink the 9th or the 10th? Does it earn a stamp? A test written after the code tends to check what the code does, which isn't always what it should do.

Seeing red matters too. If `the_drink_after_nine_stamps_is_free_and_clears_the_card` had passed against the starter, it couldn't have been checking `buy`, and you'd have found that out before trusting it. The regression check makes that step part of the stage: your file had to fail on the untouched starter and pass on your code.

The common slips are the boundary ones. `self.stamps == STAMPS_TO_FILL` tests the card before the stamp goes on; testing after it (`+= 1`, then `== 9`) makes the 9th drink free. And resetting to 1 instead of 0 gives the free drink a stamp. `a_free_drink_earns_no_stamp` catches that, and it's exactly the kind of test that's easy to leave out because the rule only says it in passing.

The third step, refactor, had little to do here. It earns its place in bigger code, where the tests let you reshape what you wrote without changing what it does.

<!-- stage: stretch1 -->
The tests in `tests/card_text.rs`, as they were at the end of this stage:

```rust
#[test]
#[should_panic(expected = "at most 9 stamps")]
fn a_card_cannot_start_fuller_than_full() {
    Card::with_stamps(10);
}

#[test]
fn a_card_reads_back_from_the_text_it_shows() -> Result<(), ParseCardError> {
    let card = Card::with_stamps(7);
    let read_back: Card = card.to_string().parse()?;
    assert_eq!(read_back, card);
    Ok(())
}

#[test]
#[ignore = "the old till's cards, such as \"7 stamps\", can't be read yet"]
fn a_card_from_the_old_till_reads_back() -> Result<(), ParseCardError> {
    let card: Card = "7 stamps".parse()?;
    assert_eq!(card, Card::with_stamps(7));
    Ok(())
}
```

And the parsing they drove:

```rust
fn from_str(text: &str) -> Result<Card, ParseCardError> {
    let stamps: u32 = text
        .strip_suffix("/9")
        .and_then(|stamps| stamps.parse().ok())
        .ok_or(ParseCardError::NotACard)?;
    if stamps > STAMPS_TO_FILL {
        return Err(ParseCardError::TooManyStamps(stamps));
    }
    Ok(Card { stamps })
}
```

`expected` is a substring, so pick the part of the message that says what went wrong, `at most 9 stamps`, and leave out the number, so the test doesn't break when someone rewords the end of it. A bare `#[should_panic]` is weaker than it looks: an `unwrap` on a `None` anywhere in the test would pass it too.

The round-trip test is the `Result` form at its best. Each `?` is a step that ought to work, and if it doesn't, the test fails with the error's debug form instead of a panic from `unwrap`. Use it where an error means "this test failed"; where the error is what you're testing, compare the `Result` with `assert_eq!` instead, as our `more_stamps_than_a_card_holds_is_an_error` does.

The ignored test records a decision that hasn't been made, in runnable form. Its reason shows in every `cargo test` run, and `cargo test -- --ignored` shows the day it starts passing. A test ignored without a reason is one nobody can safely delete or switch back on. Ignoring is also the usual home for tests that are slow or need something the machine may not have, such as a network.

<!-- stage: stretch2 -->
The fixtures, in `tests/common/mod.rs`:

```rust
#![allow(dead_code)]

static MADE: AtomicU32 = AtomicU32::new(0);

pub fn card_with(stamps: u32) -> Card {
    let mut card = Card::new();
    for _ in 0..stamps {
        assert_eq!(card.buy(), Price::Paid, "card_with({stamps})");
    }
    card
}

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new() -> TempDir {
        let count = MADE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("l8-loyalty-card-{}-{count}", process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir(&path).expect("couldn't make a temporary directory");
        TempDir { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
```

And `load`:

```rust
pub fn load(path: &Path) -> io::Result<Card> {
    let text = fs::read_to_string(path)?;
    text.trim()
        .parse()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}
```

A fixture's job is to make a test's first lines say what state it starts in, `card_with(3)`, instead of how to get there. When the way to get there changes, one function changes, not every test.

Cleanup belongs in `Drop` because a failing test doesn't reach its last line: `assert_eq!` panics, and the panic unwinds through the test, dropping its locals on the way out. A `cleanup()` call at the end would be skipped exactly when you most want to look at a clean machine, while `drop` still runs. The `drop` ignores errors on purpose: it can't return one, and panicking in `drop` while a test is already panicking aborts the whole test program.

The process id separates test programs running at once; the atomic counter separates tests on different threads inside one. The leftover directory is removed first because process ids get reused.

Most projects use the `tempfile` crate for this. Its `tempfile::tempdir()` returns a `TempDir` that works the same way, with random names and more care over permissions and races.

<!-- stage: stretch3 -->
The helper, private, and its unit tests beside it:

```rust
fn free_drinks_in(stamps: u32, drinks: u32) -> (u32, u32) {
    let per_card = STAMPS_TO_FILL + 1;
    let past_last_card = stamps + drinks % per_card;
    (
        drinks / per_card + past_last_card / per_card,
        past_last_card % per_card,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drink_after_a_full_card_is_free() {
        assert_eq!(free_drinks_in(9, 1), (1, 0));
    }

    #[test]
    fn the_biggest_round_does_not_overflow() {
        assert_eq!(free_drinks_in(9, u32::MAX), (429_496_730, 4));
    }
}
```

`buy_round` is three lines: call it, store the stamps, return the free drinks.

The plain version is `(stamps + drinks) / 10` and `(stamps + drinks) % 10`, and it's right until the sum overflows. Taking whole cards of 10 out of `drinks` first leaves at most 9 + 9 to add. That edge case is why the function deserves tests of its own: our `tests/stretch3.rs` reaches `u32::MAX` through `buy_round` too, but a unit test can say exactly which arithmetic it's checking, with nothing in the way. A loop over the drinks gets the right answer, but our test gives it two seconds, and four billion trips round a loop in a debug build took 34 seconds when we tried it.

Where a test goes follows what it's about. Our `tests/stretch3.rs` checks what a caller can see, including that a round matches buying one at a time, and it would still pass if `free_drinks_in` were rewritten as a loop or renamed. The unit tests check one function's arithmetic and change when it does. Tests in `tests/` are the ones that should never need to change while the API stays the same; unit tests are allowed to know about the inside.

Making `free_drinks_in` public so `tests/` could reach it would make it part of the API, and every later change to it a change callers can see. Rust's privacy rules let a unit test reach it without that.

`cargo test full_card` and `-- --nocapture` are for while you work: run the few tests you're changing, and see the `println!` or `dbg!` output you put in to find out why one fails.
