<!-- stage: core -->
Read the clock once, at the top, and pass the time down:

```rust
pub fn bill(account: &mut Account, reading: u64, tariff: &Tariff, clock: &impl Clock) -> Bill {
    let now = clock.now();
    let days = day_number(now).saturating_sub(day_number(account.last_billed));
    let units = reading.saturating_sub(account.last_reading);
    account.last_billed = now;
    account.last_reading = reading;
    Bill {
        account: account.number.clone(),
        issued: now,
        days,
        units,
        tariff: *tariff,
    }
}

/// The day `time` falls on, counted in whole days since 1 January 1970, UTC.
fn day_number(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() / SECONDS_PER_DAY)
}
```

Reading it once matters even with the real clock: the starter called `SystemTime::now()` three times, so the bill's `issued` and the account's `last_billed` could differ by a few nanoseconds.

The bug was dividing the *gap* by 86,400, which counts whole 24-hour periods. From 09:00 on 1 March to 00:00 on 31 March is 29 days and 15 hours; the 30th whole period would end at 09:00 on 31 March, nine hours after the bill run, so it got 29. The doc comment asks for calendar days: the days after the last bill's day, up to this one's. Divide each time by 86,400 to get its day number, then subtract. That's exact because Unix time gives every day exactly 86,400 seconds.

No test could catch it while `bill` read the real clock, and the bill run happened at 09:00, so the real clock never hit the case. A fixed clock lets a test stand on the boundary on purpose: just after midnight, just before it, twice in one day.

Here the seam came already cut, because the tests had to compile against the starter. Cutting one from nothing takes three steps: declare a trait with just the method the code needs (`trait Clock { fn now(&self) -> SystemTime; }`); write the real implementation, `SystemClock`, whose body is the call the code made before; then add the parameter and send each direct call through it. Callers change once, to pass `&SystemClock`, and nothing behaves differently until a test passes another clock. Keep the trait as small as the code needs, since every fake has to implement all of it.

`&impl Clock` makes `bill` generic: the compiler builds one copy for `SystemClock` and another for the tests' `FixedClock`. `&dyn Clock` would work too, with each call going through a table, and would be the choice if `bill` kept clocks of different types together.

<!-- stage: stretch1 -->
The library side:

```rust
pub trait Notifier {
    fn send(&self, text: &str) -> Result<(), NotSent>;
}

impl Notifier for EmailNotifier {
    fn send(&self, text: &str) -> Result<(), NotSent> {
        mail::send(&self.address, text)
    }
}

pub fn send_bill(bill: &Bill, notifiers: &[&dyn Notifier]) -> usize {
    let text = notice(bill);
    notifiers
        .iter()
        .filter(|notifier| (0..ATTEMPTS).any(|_| notifier.send(&text).is_ok()))
        .count()
}
```

And the fake, in `tests/fakes/mod.rs`:

```rust
#[derive(Default)]
pub struct RecordingNotifier {
    sent: RefCell<Vec<String>>,
}

impl RecordingNotifier {
    pub fn new() -> RecordingNotifier {
        RecordingNotifier::default()
    }

    pub fn sent(&self) -> Vec<String> {
        self.sent.borrow().clone()
    }
}

impl Notifier for RecordingNotifier {
    fn send(&self, text: &str) -> Result<(), NotSent> {
        self.sent.borrow_mut().push(text.to_string());
        Ok(())
    }
}
```

The starter's loop set `sent = true` on success and carried on, so every customer got three emails. Nobody could see it in a test, because the only notifier was the real mail relay. The fake records every call, and the first test shows three identical notices where one was wanted. `any` stops at the first `true`, so it's a retry loop with the `break` built in; a `for` with a `break` is just as good.

The trait takes `&self` because a real sender doesn't change when it sends. That leaves the fake needing a `RefCell`, which is the standard shape: the Rust Book's chapter on interior mutability uses exactly this case, a mock that records messages, as its example.

Most projects write fewer fakes by hand and use `mockall`, which generates one from the trait. Its `mock!` macro works for a trait from another crate, as the library is to a test:

```rust
use mockall::mock;

mock! {
    pub Notifier {}
    impl l8_energy_bill::Notifier for Notifier {
        fn send(&self, text: &str) -> Result<(), NotSent>;
    }
}

let mut notifier = MockNotifier::new();
notifier.expect_send().times(1).returning(|_| Ok(()));
send_bill(&bill, &[&notifier]);
```

`expect_send` sets up what the mock answers, `.with(...)` or `.withf(...)` can check the arguments, and `.times(1)` limits it to one call, so a second panics. A hand-written fake is ten lines and needs no crate; `mockall` pays off when a trait has many methods, or many tests want different answers from it.

<!-- stage: stretch2 -->
The properties:

```rust
#[test]
fn instalments_add_up_to_the_total(total in 0..=10_000_000u64, months in 1..=12u32) {
    let paid: u64 = instalments(total, months).iter().sum();
    prop_assert_eq!(paid, total);
}

#[test]
fn formatting_then_parsing_gives_the_amount_back(pence in 0..=10_000_000u64) {
    prop_assert_eq!(parse_pounds(&format_pounds(pence)), Some(pence));
}
```

And the fixes:

```rust
pub fn instalments(total: u64, months: u32) -> Vec<u64> {
    if months == 0 {
        return Vec::new();
    }
    let months = u64::from(months);
    let each = total / months;
    let left_over = total % months;
    (0..months)
        .map(|month| if month < left_over { each + 1 } else { each })
        .collect()
}

pub fn parse_pounds(text: &str) -> Option<u64> {
    let (pounds, pence) = text.strip_prefix('£')?.split_once('.')?;
    if pounds.is_empty() || pence.len() != 2 || !all_digits(pounds) || !all_digits(pence) {
        return None;
    }
    let pounds: u64 = pounds.parse().ok()?;
    let pence: u64 = pence.parse().ok()?;
    pounds.checked_mul(100)?.checked_add(pence)
}
```

The starter's `instalments` rounded `total / months` to the nearest penny and paid that every month. Twelve equal payments add up to a multiple of 12, so unless the total is itself a multiple of 12, they can't add up to it: £100.00 gave 833p twelve times, 9,996p, four pence short. A total and a number of months picked at random miss like this about three times in four, so the chance that all 256 cases pass is too small to matter: about 1 in 10 to the power 150.

`parse_pounds` read `£0.29` as the `f64` nearest 0.29, which is a shade under it, since 0.29 has no exact binary fraction. Times 100 that's 28.999999999999996, and `as u64` truncates it to 28. About one amount in seventeen between £0 and £100,000 comes back a penny short like this, so 256 cases miss it about once in five million runs. Rounding before the cast would have hidden it; reading pounds and pence as integers removes it.

Notice how simple the example tests were: 12,000 over 12, and `£12.50`. Both are round numbers, the ones floating point gets right. A property picks numbers nobody would choose, and shrinking then hands back a small one, such as 1p over 2 months, that shows the bug plainly.

<!-- stage: stretch3 -->
```rust
pub fn invoice(bill: &Bill) -> String {
    let energy = format!("Energy, {} kWh at {}p", bill.units, bill.tariff.unit_rate);
    let standing = format!(
        "Standing, {} days at {}p",
        bill.days, bill.tariff.standing_charge
    );
    format!(
        "Wainhouse Energy Co-op\nAccount {}\n\n{}{}{:>40}\n{}",
        bill.account,
        item(&energy, bill.energy()),
        item(&standing, bill.standing()),
        "-".repeat(10),
        item("Total", bill.total())
    )
}

fn item(label: &str, pence: u64) -> String {
    format!("{label:<30}{:>10}\n", format_pounds(pence))
}
```

Once `invoice` changed, the snapshot test failed and printed every line of the old and the new: the two heading lines unmarked, then `-` lines for the old three and `+` lines for the new five. That's the point of a snapshot: a change to the layout is a change to a file, so you see all of it, and a line you didn't mean to touch would show up too. The tests that check single lines catch the rules; the snapshot catches everything else.

The trap is updating the file without reading the difference. A snapshot accepted blindly tests nothing but that the code does what it does. Read it as a reviewer would, then accept it.

`insta` is the crate most projects use for this:

```rust
#[test]
fn the_invoice_matches_its_snapshot() {
    insta::assert_snapshot!(invoice(&a_bill(412, 30)));
}
```

It keeps its snapshots in a `snapshots` folder beside the test, as `.snap` files with a short header saying which assertion made them. When the output differs it saves the new one beside the old with `.new` on the end, and `cargo insta review`, from the separate `cargo-insta` tool, shows each difference and asks whether to accept it. The `INSTA_UPDATE` environment variable chooses what a run writes, and with it set to `no` nothing is written, which is what insta's default does when it detects CI. That's why this challenge compares with a file by hand: the runner can't install `cargo-insta` or set the variable, and an edit to a file needs neither.
