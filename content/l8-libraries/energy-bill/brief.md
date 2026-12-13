Wainhouse Energy is a community energy co-op, and a small Rust library works out its customers' bills. The library reads the computer's clock and sends its own emails, so the only tests anyone wrote are three examples at the bottom of `src/lib.rs`, which touch neither, and customers keep finding the bugs instead. Over four stages you'll give the library *seams*, places where a test can put something of its own in place of the clock or the mail server, and then use three kinds of test that find what examples miss: fakes, properties and snapshots.

`Cargo.toml` already has the one crate this challenge uses, `proptest`, under `[dev-dependencies]`, for stretch 2. Its default features are off apart from `std`: the others run test cases in separate processes and put time limits on them, which nothing here needs, and leaving them out makes the first build quicker.

<!-- stage: core -->
Here is what the library knows about a household, and what it makes:

```rust
pub struct Tariff {
    pub unit_rate: u64,          // pence for each kWh
    pub standing_charge: u64,    // pence for each day, however little is used
}

pub struct Account {
    pub number: String,          // such as "WE-10442"
    pub last_billed: SystemTime, // when the last bill was issued
    pub last_reading: u64,       // kWh on the meter at the last bill
}

pub struct Bill {
    pub account: String,
    pub issued: SystemTime,
    pub days: u64,               // days of standing charge
    pub units: u64,              // kWh used since the last bill
    pub tariff: Tariff,
}

impl Bill {
    pub fn energy(&self) -> u64      // units * unit_rate, in pence
    pub fn standing(&self) -> u64    // days * standing_charge, in pence
    pub fn total(&self) -> u64
}

pub fn bill(account: &mut Account, reading: u64, tariff: &Tariff, clock: &impl Clock) -> Bill
```

`bill` is run when a meter is read. It bills the kWh used since the last reading, and a standing charge for **each day after the day of the last bill, up to and including the day of this one**, with days running from midnight to midnight UTC. Then it moves the account on: `last_billed` becomes the time of this bill, and `last_reading` the new reading. Billed at 09:00 on 1 March and again at 09:00 on 31 March, that's 2 to 31 March: 30 days.

**Time in the standard library.** `std::time::SystemTime` is a moment by the computer's clock, and `SystemTime::now()` reads it. `UNIX_EPOCH`, in the same module, is midnight at the start of 1 January 1970, UTC. `time.duration_since(UNIX_EPOCH)` gives the `Duration` from then until `time`, as a `Result` that's an `Err` if `time` is earlier, and a `Duration`'s `as_secs()` gives it in whole seconds. Unix time leaves out leap seconds, so every day in it is exactly 86,400 seconds: divide by that and you have the number of the day. The other way round, `UNIX_EPOCH + Duration::from_secs(n)` is a `SystemTime`, which is how the tests make theirs.

**A seam.** `bill` calls `SystemTime::now()` itself, so it bills for whatever time it happens to be when it runs, and no test can choose. The way out is to ask for the time through a trait, so the real program passes the real clock and a test passes one of its own. Here's the shape on a board game whose turns roll a dice:

```rust
pub trait Dice {
    fn roll(&self) -> u8;
}

pub fn take_turn(board: &mut Board, dice: &impl Dice) {
    let spaces = dice.roll();      // the only place the turn finds out what it rolled
    // ...
}

// in a test: a dice that always rolls what it was made with
struct LoadedDice(u8);

impl Dice for LoadedDice {
    fn roll(&self) -> u8 {
        self.0
    }
}

take_turn(&mut board, &LoadedDice(6));
```

`&impl Dice` is the generic parameter from Level 5: the compiler makes one copy of `take_turn` for the real dice and another for `LoadedDice`.

For the clock, the seam is already cut. The core tests name the trait and pass a clock of their own to `bill`, and they have to compile against the code you start with, so the starter already has the trait, a clock that reads the computer's, and the parameter:

```rust
pub trait Clock {
    fn now(&self) -> SystemTime;
}

pub struct SystemClock;           // its now() is SystemTime::now()
```

But nothing reads `clock`. The compiler says so as it builds the starter: "unused variable: `clock`". A seam only helps if the code goes through it, so your job is to use it everywhere: everything `bill` and the functions it calls do with the time, they do with the time `clock` gives, read once. When you're done, nothing in the library calls `SystemTime::now()` except `SystemClock`.

The core tests have a clock of their own, `FixedClock`, which always says the time it was made with, like `LoadedDice`. On the starter all six fail, since the bill's time and its days come from today's date. Once `clock` is used, five pass, and the sixth is a test nobody could write before, because it needs the bill run to happen at exactly midnight:

```text
thread 'a_bill_run_at_midnight_counts_the_new_day' (...) panicked at tests/core.rs:72:5:
assertion `left == right` failed: billed at 09:00 on 1 March, now 00:00 on 31 March: 2 to 31 March is 30 days
  left: 29
 right: 30
```

The number in brackets is the thread's id, and changes from run to run. The co-op's bill run normally starts at nine in the morning, which is why nobody noticed. Find out why `bill` counts 29, and fix it. The doc comment on `bill` is right; the code is wrong.

<!-- stage: stretch1 -->
When a bill is ready, the customer is told. The starter does that in `send_bill`, which emails a notice through the co-op's mail relay, `mail::send`, and tries again if the relay refuses it. The text is `notice(bill)`:

```rust
pub struct NotSent;                                                  // a notice that didn't go
pub fn notice(bill: &Bill) -> String                                 // "Your bill for account WE-10442 is ready: £118.30 for 30 days."
pub fn send_bill(bill: &Bill, address: &str) -> bool                 // the starter's
```

A test of `send_bill` would send real email, so there isn't one, and customers have been telling the co-op what's wrong with it instead. Some of them want a text message as well as an email, too. Give it a seam, as you did the clock:

```rust
pub trait Notifier {
    fn send(&self, text: &str) -> Result<(), NotSent>;
}

pub struct EmailNotifier {
    pub address: String,
}                                                                    // a Notifier that calls mail::send

pub fn send_bill(bill: &Bill, notifiers: &[&dyn Notifier]) -> usize
```

`send_bill` sends `notice(bill)` through each notifier in turn. If a notifier returns `Err(NotSent)`, it tries that one again, up to three tries in all, and it stops trying as soon as one gets through. One notifier failing doesn't stop the others. It returns how many of the notifiers got the notice through.

**`&dyn` or `impl`.** The clock is one type for the whole call, so `&impl Clock` fits it. A customer's notifiers are different types in one list, an email and a text, and a slice holds one type of element. `&[&impl Notifier]` is a slice of references to one type, chosen by the caller, so `&[&email, &text]` wouldn't compile. `&dyn Notifier`, a trait object from Level 5, is one type that any notifier can be: each call through it finds the type's `send` at run time. The tests pass a slice that mixes your fake with notifiers of their own, so with `impl` in place of `dyn` they stop with **E0308** "mismatched types", such as "expected `&Unreachable`, found `&RecordingNotifier`".

**A fake that records.** A *fake* is a type that implements the trait for tests, and does something a test can check in place of the real work. Write one, in `tests/fakes/mod.rs`, which the starter has with nothing in it yet:

```rust
pub struct RecordingNotifier { /* your fields */ }

impl RecordingNotifier {
    pub fn new() -> RecordingNotifier
    pub fn sent(&self) -> Vec<String>    // every notice it was sent, oldest first
}

impl Notifier for RecordingNotifier      // gets every notice through, and keeps a copy
```

`Notifier::send` takes `&self`, because sending a message doesn't change a real notifier. Recording one does change the fake, so its list goes in a `RefCell`, as in Band practice. Cargo builds each `.rs` file directly in `tests/` as a test program of its own, but not a `mod.rs` in a folder under it: `tests/stretch1.rs` takes the fake in with `mod fakes;`, and uses it as `fakes::RecordingNotifier`. Testers have names for the kinds: a *stub* only gives canned answers, a *spy* also records how it was called so the test can check, and a *mock* is told in advance what calls to expect and checks them itself. Most people call all of them mocks, and `RecordingNotifier` is a spy.

Until the trait and your fake exist, the stage's tests stop with **E0432** "unresolved import `fakes::RecordingNotifier`", labelled "no `RecordingNotifier` in `fakes`", and "unresolved imports `l8_energy_bill::EmailNotifier`, `l8_energy_bill::Notifier`". While `send_bill` still takes an address, they stop with **E0308** "mismatched types": "expected `&str`, found `&[&RecordingNotifier; 1]`". Then they run, and your fake shows what the customers have been complaining about.

<!-- stage: stretch2 -->
The co-op lets customers pay a bill in monthly instalments, and three functions handle the money:

```rust
pub fn instalments(total: u64, months: u32) -> Vec<u64>   // total pence shared over the months
pub fn format_pounds(pence: u64) -> String                // 1205 is "£12.05"
pub fn parse_pounds(text: &str) -> Option<u64>            // "£12.05" is Some(1205)
```

The examples at the bottom of `src/lib.rs` test each one with a single input, and pass: run them with `cargo test --lib`. Customers still find that their instalments don't add up to their bill, and that an amount typed back in from an invoice isn't always the amount on it.

**Properties.** An example test checks one input you thought of. A *property* is a rule that should hold for every input, such as "reversing a list twice gives the list back", and a property test checks it against inputs it makes up. With `proptest`, each argument of a test comes from a *strategy*, which says what values to make: `0..100u32` and `1..=12u32` are ranges, `any::<u64>()` is any value of the type, and `prop::collection::vec(any::<u32>(), 0..20)` is a vector of up to 19 of them. Each property runs 256 times, with new values each time, inside the `proptest!` macro. `tests/props.rs` in the starter has one property, on something that isn't the exercise:

```rust
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn reversing_a_list_twice_gives_it_back(list in prop::collection::vec(any::<u32>(), 0..20)) {
        let mut twice = list.clone();
        twice.reverse();
        twice.reverse();
        prop_assert_eq!(twice, list);
    }
}
```

Each argument is written `name in strategy`. `prop_assert_eq!` is `assert_eq!` for properties: it hands a failure back to proptest instead of panicking. proptest copes with a panic too, but every panic prints its message, and with `prop_assert_eq!` the only message is the final one. When a case fails, proptest *shrinks* it: it tries simpler inputs, numbers binary-searched towards zero, shorter vectors, and keeps the simplest one that still fails. The test then fails with a message that starts "Test failed:", gives the assertion, then a line "minimal failing input:" with the values, such as `total = 1, months = 2`. The values differ from run to run, and "simplest" means the simplest the search found, not always the smallest that fails.

The `#![proptest_config(...)]` line inside the macro sets every property's configuration, and this one turns off *failure persistence*. Left on, proptest saves the seed of each failing case in a file beside the test, here `tests/props.proptest-regressions`, and runs those cases first every time after that. In a project that's worth having, and committed with the code; here it would leave a file in your challenge folder that nothing checks. Keep the configuration as it is.

Add two properties to `tests/props.rs`, in the same `proptest!` block:

- **Instalments add up to the total**: for any total from 0 to 10,000,000 pence (£100,000) and any number of months from 1 to 12, the instalments add up to exactly the total.
- **Formatting then parsing gives the amount back**: for any amount from 0 to 10,000,000 pence, `parse_pounds(&format_pounds(pence))` is `Some(pence)`.

Run them with `cargo test --test props`, before you change anything else. The stage checks them with a regression check, as Loyalty card did: your `tests/props.rs` is run against the original starter code, where it must fail, and against yours, where it must pass. It's copied onto the original by itself, so it can use only the three functions above, as they are now. A check also reads `tests/props.rs` for a call to each of `instalments(`, `format_pounds(` and `parse_pounds(`, so both properties are there: call the functions with their arguments, as the properties above describe, not only name them in a `use`. Neither check can tell a property from an example: the properties are how you find the bugs, and the stage's own tests check the fixes.

Then fix the two functions, in whole pence with no floating point anywhere:

- `instalments` gives `months` amounts that add up to exactly `total`, differ by a penny at most, and put any pennies left over in the first months: £100.00 over 12 months is four of 834p and eight of 833p. No months gives an empty `Vec`.
- `parse_pounds` reads exactly what `format_pounds` writes: `£`, one or more digits, a point, and exactly two digits. Anything else, such as `£12.3`, `£12` or `12.34`, is `None`.

<!-- stage: stretch3 -->
The invoice is the bill as the customer reads it, and `invoice(bill)` writes it today like this:

```text
Wainhouse Energy Co-op
Account WE-10442
Energy: 412 kWh, £103.00
Standing charge: 30 days, £15.30
Total: £118.30
```

Customers want to see the rates, and the co-op wants the amounts in a column. Change it to this:

```text
Wainhouse Energy Co-op
Account WE-10442

Energy, 412 kWh at 25p           £103.00
Standing, 30 days at 51p          £15.30
                              ----------
Total                            £118.30
```

After the two heading lines comes a blank line. Each line with an amount on it is 40 characters: what it's for, left-aligned in 30, then the amount, right-aligned in 10. Above the total, a rule of ten `-` ends at the same column. Ending every line with a newline, the last one too, is the convention for text files, though no check looks for it. Receipt printer's `{:<30}` and `{:>10}` do the aligning.

**A snapshot test.** A test that compares the whole of a long output with a string in the test is hard to read and painful to change. A *snapshot test* keeps the expected output in a file of its own, compares the output with it, and when they differ prints the difference. If the change was a mistake, you fix the code; if it's what you meant, you update the file, and the change to the file goes into version control with the change to the code, where a reviewer sees exactly what the customer will see.

`tests/stretch3.rs` has one, `the_invoice_matches_its_snapshot`. It uses a helper in `tests/common/mod.rs`, `assert_snapshot(name, actual)`, which reads `tests/snapshots/<name>`, finds it from the `CARGO_MANIFEST_DIR` that Cargo sets while it builds, so it works wherever the tests run from, and compares it with `actual`. Line endings, spaces at the end of a line and blank lines at the end don't count, so an editor on Windows can't fail it. If they still differ, it panics with every line of both, `-` before a line only in the snapshot and `+` before a line only in the output, worked out with a longest-common-subsequence diff so that one changed line shows as one change, and then the output in full.

On the starter that test passes and the rest fail, since `tests/snapshots/invoice.txt` holds today's invoice. Change `invoice`, run the tests, and read what the snapshot test prints: it should show the lines you meant to change and no others. Then update `tests/snapshots/invoice.txt` by hand.
