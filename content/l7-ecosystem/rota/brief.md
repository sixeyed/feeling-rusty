Larkspur Café opens every day of the week, and the owner wants a program that works out who's on shift. Dates are harder than they look, with months of different lengths, leap years and weeks that run into the next year, and shuffling fairly is easy to get subtly wrong, so this crate leaves both to crates other people have written and tested: `chrono` for dates and `rand` for shuffling.

Bank import came with its crates already in `Cargo.toml`. In this challenge you add each crate yourself, when a stage first needs it. This brief describes `chrono` 0.4 and `rand` 0.10. If `cargo add` gives you a later version, the brief still holds for any 0.4 of `chrono`. For `rand`, a version after 0.10 may have changed names, as 0.9 and 0.10 both did.

<!-- stage: core -->
The starter doesn't build. `src/lib.rs` begins with `use chrono::NaiveDate;`, and `Cargo.toml` has no `chrono` in it:

- **E0432** "unresolved import `chrono`", labelled "use of unresolved module or unlinked crate `chrono`", with the help "if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`".

The help is nearly right. Run this in the challenge folder:

```text
cargo add chrono@0.4 --no-default-features
```

It adds this line under `[dependencies]` in `Cargo.toml`:

```toml
chrono = { version = "0.4", default-features = false }
```

You could type the line yourself. Two things about it:

- **The version is a range, not a pin.** `"0.4"` means any 0.4 release, never 0.5. For a crate whose version starts with 0, cargo treats the second number as the one that marks a breaking change. For a crate at 1.0 or later, the first number does. That's why the command says `@0.4`: without it, `cargo add` takes the newest release of all, writes it in full, such as `"0.4.46"` (0.4.46 or any later 0.4), and once `chrono` publishes 0.5, that's what you'd get, and code written for this brief might not compile. The exact version cargo picks, the newest 0.4, is recorded in `Cargo.lock`, which `cargo add` writes as it finishes (its "Locking" line), and stays there until you run `cargo update`.
- **Features.** A crate can have optional parts, called *features*, that are compiled only if someone asks for them. Most crates switch some on by *default*. `chrono`'s defaults include reading the system clock and the computer's time zone, which a rota doesn't need, and `default-features = false` turns the defaults off. Stretch 3 comes back to features.

The first build after that is slower: cargo downloads `chrono` and the few small crates it needs, and compiles them. It does that once: later builds use the compiled copies.

`chrono::NaiveDate` is a date with no time of day and no time zone. Here's the shape on a library loan:

```rust
use chrono::{Days, NaiveDate};

let lent = NaiveDate::from_ymd_opt(2026, 3, 30).unwrap();  // None for a date that doesn't exist
let due = lent + Days::new(14);                             // 2026-04-13
let first_three: Vec<NaiveDate> = lent.iter_days().take(3).collect();
                                                            // 30 and 31 March, then 1 April
```

`NaiveDate` is `Copy`, compares with `==` and `<`, and `{}` prints it as `2026-04-13`. `iter_days` is an iterator over the date and every day after it.

The starter has the type and the function the tests use. Write the body of `week_of_shifts`:

```rust
pub struct Shift { pub date: NaiveDate, pub person: String }

pub fn week_of_shifts(first_day: NaiveDate, staff: &[&str]) -> Vec<Shift>
```

The week is the seven days from `first_day`, one shift a day. The first day goes to the first person in `staff`, the next day to the next person, and after the last person it starts again from the first. With more people than days, the ones at the end of the list have the week off, and with no staff there are no shifts.

```rust
week_of_shifts(monday, &["Asha", "Ben", "Cara"])
// Asha on 14 December 2026, Ben on the 15th, Cara on the 16th, Asha on the 17th, ... Asha on the 20th
```

The tests make their dates with `NaiveDate::from_ymd_opt`, and compare what you return with `Shift`s of their own. They include a week that runs into the next year, and one with the 29th of February 2028 in it. Once `chrono` is in `Cargo.toml` they build, and fail with the starter's `todo!` until you replace it.

<!-- stage: stretch1 -->
The owner types dates, such as `2026-12-14`, and wants the rota written out. Add these to `src/lib.rs`:

```rust
pub fn parse_day(text: &str) -> Result<NaiveDate, chrono::ParseError>
pub fn monday_of(day: NaiveDate) -> Option<NaiveDate>
pub fn is_weekend(day: NaiveDate) -> bool
pub fn rota_text(shifts: &[Shift]) -> String
```

- `parse_day` reads a date written as year, month and day, separated by `-`, as `2026-12-14` is. Anything else is an error: `14/12/2026`, a date that doesn't exist such as `2026-02-29`, and a date with more after it.
- `monday_of` gives the Monday on or before `day`, so a rota can start on the Monday of whatever week the owner names. It's `None` if that Monday would be before `NaiveDate::MIN`, the earliest date a `NaiveDate` can hold, which is a Thursday in the year −262143.
- `is_weekend` is `true` for a Saturday or a Sunday.
- `rota_text` writes one line for each shift, each ending in `\n`: the date, written so that `parse_day` reads it back, then a space and the person's name, then ` (weekend)` if it's a Saturday or Sunday shift.

```text
2026-12-18 Ben
2026-12-19 Cara (weekend)
```

`chrono` reads text with a pattern of *format specifiers*, each a `%` and a letter. Here's the shape on a time of day, `NaiveTime`:

```rust
NaiveTime::parse_from_str("09:30", "%H:%M")     // Ok: hours, a colon, minutes
NaiveTime::parse_from_str("9.30am", "%H:%M")    // Err
```

`NaiveDate` has a `parse_from_str` of the same shape, and the full list of specifiers is on the page "Format specifiers" in the Library. A `chrono::ParseError` says why reading failed; the tests only check that it's an `Err`, never its message.

What day of the week a date is comes from the trait `chrono::Datelike`, as `weekday()`, which returns a `chrono::Weekday`: an enum with `Mon`, `Tue` and so on to `Sun`. `Weekday` can number its days in more than one way, and the methods say which in their names. Read their docs before you pick one.

Adding or taking away `Days` with `+` and `-` panics if the answer is out of range, with "`NaiveDate - Days` out of range". `monday_of` mustn't panic, even on `NaiveDate::MIN`.

Until the functions exist the tests stop with **E0432** "unresolved imports `l7_rota::is_weekend`, `l7_rota::monday_of`, `l7_rota::parse_day`, `l7_rota::rota_text`". On the way you may meet **E0624** "method `weekday` is private", with the help "trait `Datelike` which provides `weekday` is implemented but not in scope; perhaps you want to import it".

<!-- stage: stretch2 -->
Always giving Monday to whoever is first on the list isn't fair. Shuffle who gets which day, with a random number generator that the caller hands in:

```rust
pub fn shuffled_week(first_day: NaiveDate, staff: &[&str], rng: &mut impl Rng) -> Vec<Shift>
```

The week is the same seven days as `week_of_shifts`, and the rota is fair:

- Everybody's share differs by at most one: with three staff, one person works three days and the other two work two each.
- Nobody works two days running, as long as there are at least two staff.
- Who gets which day comes from `rng`, and from nothing else. Two generators in the same state give the same rota.

This stage's tests need `rand`, so they stop with **E0433** "cannot find module or crate `rand` in this scope" and **E0432** "unresolved import `rand`", each with the help to `cargo add rand`. Run it with the version this brief describes, `cargo add rand@0.10`, which adds `rand = "0.10"`: `rand` 0.9 and 0.10 both renamed things, and a later 0.x may again. This time leave the default features on: they include the generators the tests use. The tests also stop with **E0432** "unresolved import `l7_rota::shuffled_week`" until the function exists.

In `rand` 0.10, `rand::Rng` is the trait every generator implements. It only makes raw numbers. The methods that turn them into something useful, such as `random_range`, are on `rand::RngExt`, which every `Rng` has too. Older code and older answers on the web use other names. `thread_rng()` and `gen_range` became `rng()` and `random_range` in 0.9, and are gone in 0.10. In 0.10, the trait that was `RngCore` became `Rng`, and the methods of the old `Rng` moved to `RngExt`. Here's the shape on a dice roll:

```rust
use rand::rngs::StdRng;
use rand::{Rng, RngExt, SeedableRng};

fn roll(rng: &mut impl Rng) -> u32 {
    rng.random_range(1..=6)
}

let mut seeded = StdRng::seed_from_u64(2026);   // the same numbers every time it's made with 2026
roll(&mut seeded);
roll(&mut rand::rng());                         // a generator for this thread, seeded by the operating system
```

`roll` doesn't choose its generator, so a program can pass `rand::rng()` and a test can pass a seeded one. A function that calls `rand::rng()` itself can't be tested that way. `seed_from_u64` belongs to the trait `rand::SeedableRng`, which has to be in scope. For picking from and shuffling slices, `rand` has traits in `rand::seq`.

What a seed promises is narrower than it sounds. `StdRng`'s documentation says its algorithm may change in any release of `rand`, and that its results may depend on the platform, so seed 2026 can give a different rota after a `cargo update`, or on another computer. The tests never check for one particular rota. They check the rules above for fifty seeds each, that the same seed gives the same rota twice, and that twenty seeds don't all give the same one. One test passes a `rand::rngs::SmallRng` rather than a `StdRng`.

<!-- stage: stretch3 -->
Two jobs: bring in some older code without its old crate, and turn on a `chrono` feature without turning on the rest.

`src/stretch3.rs` came from the café's old rota program. It knows the days the café is closed, and keeps them in two statics made with the `lazy_static!` macro from the `lazy_static` crate:

```rust
lazy_static! {
    pub static ref CLOSED_DAYS: Vec<NaiveDate> = /* read from CLOSED */;
    static ref CLOSED_SET: HashSet<NaiveDate> = /* made from CLOSED_DAYS */;
}
```

Each `static ref` makes a static of a hidden type that derefs to the type written after the colon, and works out its value the first time it's used. That's what `LazyLock` from Toll booth does, and the `lazy_static` crate's documentation says the crate has been replaced by `LazyLock`.

The module isn't part of the crate yet, so the tests stop with **E0432** "unresolved import `l7_rota::stretch3`". Add `pub mod stretch3;` to `src/lib.rs`, and the module doesn't build. Until it does, nothing in the crate builds, so the earlier stages' tests stop too:

- **E0432** "unresolved import `lazy_static`", with the help "if you wanted to use a crate named `lazy_static`, use `cargo add lazy_static` to add it to your `Cargo.toml`".
- **E0425** "cannot find value `CLOSED_SET` in this scope", because the macro that would have made it couldn't be found.

Don't take the help this time. Rewrite both statics with `std::sync::LazyLock`, so the module needs nothing but `chrono`. The tests name `CLOSED_DAYS`'s type, `LazyLock<Vec<NaiveDate>>`. `CLOSED_SET` is private, so no test can see it, and a check reads `src/stretch3.rs` to make sure that **no `lazy_static` is left in it**, comments aside. `is_closed` keeps working as it is.

Then the door needs a notice. Add to `src/stretch3.rs`:

```rust
pub fn closed_notice(day: NaiveDate) -> Option<String>
```

It's `Some("Closed on Friday 25 December")` on a closed day: the day of the week and the month in full, and the day of the month without a leading zero. On a day the café is open, it's `None`. `chrono` writes a date in any form with `format`, which takes the same specifiers as `parse_from_str`. This form is `"%A %-d %B"`, and the tests check your notices against it, as `format!("Closed on {}", day.format("%A %-d %B"))`.

That doesn't build yet:

- **E0599** "no method named `format` found for struct `NaiveDate` in the current scope": in your code if it calls `format`, and in the tests whatever your code does.

The method is in `chrono`, but it isn't compiled in. Some of a crate's API exists only when a feature is on, and on docs.rs each such item says "Available on crate feature ... only". Find the feature `format` needs and turn it on. `cargo add` does that too, with `--features`. Leave the defaults off: a second check reads `Cargo.toml` and wants **`default-features`** in it, and not set to `true`. It's a simple text check, so it can't tell which dependency the setting is on: keep it on `chrono`'s.

Features only ever add. Turning one on never takes anything away, and when several crates in a build ask for different features of the same crate, cargo compiles that crate once, with every feature any of them asked for. So a crate you depend on can turn on features you left off, and nothing you do can turn them off again.
