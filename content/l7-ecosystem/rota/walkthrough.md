<!-- stage: core -->
First `Cargo.toml`, then the body.

```toml
[dependencies]
chrono = { version = "0.4", default-features = false }
```

```rust
pub fn week_of_shifts(first_day: NaiveDate, staff: &[&str]) -> Vec<Shift> {
    first_day
        .iter_days()
        .take(7)
        .zip(staff.iter().cycle())
        .map(|(date, person)| Shift {
            date,
            person: person.to_string(),
        })
        .collect()
}
```

`zip` stops as soon as either side runs out. `take(7)` makes the days run out after a week, and `cycle` goes round the staff for ever, so with any staff at all there are seven shifts. With no staff, `cycle` on an empty iterator has nothing to repeat and ends at once, so the empty case needs no `if`. A loop with an index is just as good:

```rust
let mut shifts = Vec::new();
if staff.is_empty() {
    return shifts;
}
for n in 0..7 {
    shifts.push(Shift {
        date: first_day + Days::new(n),
        person: staff[n as usize % staff.len()].to_string(),
    });
}
```

There the `if` is needed, because `% 0` panics. "attempt to calculate the remainder with a divisor of zero" is the message.

The point of the stage is what you didn't write. `chrono` knows that December has 31 days, that 2028 is a leap year, and that 31 December is followed by 1 January. Hand-written date arithmetic tends to get one of those wrong. `from_ymd_opt` returns an `Option` because `2026-02-30` isn't a date, and once you have a `NaiveDate`, it's a real one.

On the version: `cargo add chrono@0.4` wrote `"0.4"`, a caret requirement for any 0.4 release. A plain `cargo add chrono` would have written the newest version in full, such as `"0.4.46"`, which means 0.4.46 or a later 0.4: a floor as well, for code that relies on something added in 0.4.46. But run once `chrono` 0.5 is out, a plain `cargo add` would write 0.5, which is why the brief names the version. The exact version you build with is the one in `Cargo.lock`.

`default-features = false` means `chrono` compiles without its defaults: `clock` (the current time, which brings in `iana-time-zone` to read the computer's time zone), `std`, `oldtime` and `wasmbind`. Nothing in a rota asks what time it is now. A function that did would be hard to test, for the same reason `run` in Tide gauge took its environment as a parameter.

<!-- stage: stretch1 -->
Four small functions, each leaning on `chrono`.

```rust
use chrono::{Datelike, Days, NaiveDate, ParseError, Weekday};
use std::fmt::Write;

pub fn parse_day(text: &str) -> Result<NaiveDate, ParseError> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
}

pub fn monday_of(day: NaiveDate) -> Option<NaiveDate> {
    let since_monday = day.weekday().num_days_from_monday();
    day.checked_sub_days(Days::new(u64::from(since_monday)))
}

pub fn is_weekend(day: NaiveDate) -> bool {
    matches!(day.weekday(), Weekday::Sat | Weekday::Sun)
}

pub fn rota_text(shifts: &[Shift]) -> String {
    let mut text = String::new();
    for shift in shifts {
        let weekend = if is_weekend(shift.date) { " (weekend)" } else { "" };
        // Writing to a String can't fail.
        let _ = writeln!(text, "{} {}{weekend}", shift.date, shift.person);
    }
    text
}
```

`parse_from_str` checks the whole text against the pattern, and then checks that the date exists. That's why `2026-02-29` and `2026-12-14 Asha` are both errors. `"2026-12-14".parse::<NaiveDate>()`, through `NaiveDate`'s `FromStr`, reads that form too.

`Weekday` has four numbering methods. `num_days_from_monday` counts Monday as 0 and `number_from_monday` counts it as 1 (the ISO 8601 number); `num_days_from_sunday` counts Sunday as 0 and `number_from_sunday` counts it as 1. The number of days back to Monday is the first of these, and `days_since(Weekday::Mon)` gives the same. With `number_from_monday` or `num_days_from_sunday`, a Monday is 1, so it goes back one day to the Sunday before; with `number_from_sunday` it's 2, and goes back to the Saturday.

`checked_sub_days` returns `None` where `-` would panic. A rota will never reach the year −262143, but the habit is the point. A date that comes from outside the program, as `parse_day`'s do, can be anything its parser accepts, and a library that panics on an odd input takes the whole program down with it.

`rota_text` writes into a `String` with `writeln!`, which needs `std::fmt::Write` in scope. It's the text cousin of the `io::Write` from Tide gauge, and writing to a `String` never fails. `shift.date` goes in with `{}`, and `NaiveDate`'s `Display` is documented to write `%Y-%m-%d`, which is why the text reads back with `parse_day`. `push_str(&format!(...))` does the same job with an extra `String` for each line.

<!-- stage: stretch2 -->
Shuffle the people, then share out the week as before.

```toml
rand = "0.10"
```

```rust
use rand::seq::SliceRandom;
use rand::Rng;

pub fn shuffled_week(first_day: NaiveDate, staff: &[&str], rng: &mut impl Rng) -> Vec<Shift> {
    let mut order = staff.to_vec();
    order.shuffle(rng);
    week_of_shifts(first_day, &order)
}
```

The rule that decides it is "nobody works two days running". Shuffling the days, or the names after the week was dealt, keeps everyone's share fair but can put Cara on Friday and Saturday. Picking a random person for each day can give Asha four days and Ben one. Shuffling the order of the staff, then dealing the week round them as core does, keeps both rules for every order the shuffle can produce. `shuffle`'s documentation says every order is equally likely. `staff.to_vec()` makes a `Vec<&str>` you own, since `shuffle` changes the slice in place and `staff` is borrowed. It copies the references, not the names.

`rng` is passed on as it is. It's already a `&mut`, and `shuffle` takes `&mut R` where `R: Rng + ?Sized`. Passing it on is what makes the seeded tests work. A `shuffled_week` that called `rand::rng()` would compile and give a fair rota, but a different one every time, and the same-seed test catches it. Taking the generator as a parameter is the same move as Tide gauge's `run` taking its input and output: whatever varies comes from the caller, so a test can fix it.

Why do the tests check properties and not a rota? A seeded `StdRng` gives the same numbers every time *with the same build*. Its documentation says the algorithm may change in any release, which a `cargo update` could move you to, and that results may be platform-dependent. Where a program really needs the same numbers for ever, from a saved game seed for instance, the docs point to a generator named after its algorithm, such as `rand::rngs::Xoshiro256PlusPlus`, or `ChaCha12Rng` behind `rand`'s `chacha` feature. Those come with a promise of reproducibility that `StdRng` doesn't make.

`rand`'s defaults are on here: `std`, `std_rng` for `StdRng`, `sys_rng` for seeds from the operating system, and `thread_rng` for `rand::rng()`. A library that only shuffles with a generator it's given could turn most of them off, much as the next stage does with `chrono`.

<!-- stage: stretch3 -->
`LazyLock` in place of the macro, and one feature.

```rust
use chrono::NaiveDate;
use std::collections::HashSet;
use std::sync::LazyLock;

pub static CLOSED_DAYS: LazyLock<Vec<NaiveDate>> = LazyLock::new(|| {
    CLOSED
        .lines()
        .map(|line| line.parse().expect("every line of CLOSED is a date"))
        .collect()
});

static CLOSED_SET: LazyLock<HashSet<NaiveDate>> =
    LazyLock::new(|| CLOSED_DAYS.iter().copied().collect());

pub fn closed_notice(day: NaiveDate) -> Option<String> {
    is_closed(day).then(|| format!("Closed on {}", day.format("%A %-d %B")))
}
```

```toml
chrono = { version = "0.4", default-features = false, features = ["alloc"] }
```

`lazy_static!` and `LazyLock` do the same job: a static whose value is worked out on first use, once, with other threads waiting while it's built. The macro came first, from before Rust could do this in the standard library. It makes a hidden type for each static that derefs to the type you wrote, which is why the old `CLOSED_DAYS` had no type you could name. `LazyLock<T>` is a type in `std`, stable since Rust 1.80. It's an ordinary `static` with a type anyone can read, it needs no macro and no dependency, and `LazyLock::new` is a `const fn`, so it can go in a `static`. `CLOSED_SET`'s closure uses `CLOSED_DAYS`, which builds the days the first time the set is built. A chain like that is fine. The `lazy_static` docs warn that lazy statics whose initialisation depends on each other can deadlock, and the same care applies to `LazyLock`: never let one's closure come back round to itself.

`format` needs `chrono`'s `alloc` feature: `chrono` compiles it, and the `DelayedFormat` it returns, only when `alloc` is on. `DelayedFormat` writes the text when it's displayed, here by `format!`. `features = ["alloc"]` turns on just that. Deleting `default-features = false` would have worked too, since the defaults include `std`, which turns on `alloc`. But it would also bring back `clock` and its time-zone crate, which nothing here uses. A feature is a request for more, never less, so the only way to keep a feature off is not to ask for it anywhere.

Two things about leaving defaults off. On a fast machine the difference to this crate's first build is a fraction of a second. What it changes more is how much code you depend on: a crate you don't compile can't break your build and doesn't need checking. And it isn't always yours to decide: cargo builds each crate once with every feature asked for, so a feature that another of your dependencies turns on is on for you too.
