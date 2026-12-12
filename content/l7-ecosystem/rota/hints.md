<!-- stage: core -->
Two things move together through the week: the day, which goes forward one at a time, and the person, who goes through the list and back to its start. How would you step through each one, and how would you pair them up?

---

`first_day.iter_days()` (or `+ Days::new(n)`) gives the days, and `.take(7)` stops it at a week. For the staff, the remainder operator `%` turns a day's number into a place in the list. Or look at `Iterator::cycle`, which goes round a list for ever, and ask what it does with an empty one.

---

It's all in `week_of_shifts`: a loop or an iterator over the seven days that picks each day's person from where that day comes in the week. The case to decide first is no staff at all: `%` by zero panics, and some ways of going round a list simply stop, so know which yours does before the last test tells you.

<!-- stage: stretch1 -->
Three of these functions ask `chrono` a question about a date, and one writes text. For `monday_of`: how far back is the Monday from any given day, and what if going back that far falls off the start of the calendar?

---

`NaiveDate::parse_from_str` with a pattern of `%Y`, `%m` and `%d`. `Datelike::weekday` and `Weekday::num_days_from_monday`, which counts Monday as 0. `checked_sub_days`, which returns an `Option` where `-` would panic. `{}` on a `NaiveDate` already writes it the way `parse_day` reads it.

---

`parse_day` is one call to `chrono`. In `monday_of`, the answer comes from one checked subtraction; the work is turning the weekday into how many days that is, and the `u32` from the numbering methods isn't the `u64` that `Days::new` takes. `is_weekend` compares the weekday with two of `Weekday`'s variants. `rota_text` builds its `String` in a loop over the shifts, and asks `is_weekend` about each.

<!-- stage: stretch2 -->
Something has to be shuffled, and there are two candidates: the seven days, or the list of people. Which one keeps every rule, especially "nobody works two days running", and what have you already written that keeps that rule for you?

---

`rand::seq::SliceRandom::shuffle(&mut self, rng)` shuffles a slice in place, using the generator you pass. The slice you're given is `&[&str]`, which you can't shuffle in place: it's borrowed, not yours.

---

All the work is in `shuffled_week`, and most of it is already done by `week_of_shifts`: the random part comes before it, not after, and works on something `shuffled_week` owns. Pass on the `rng` parameter rather than calling `rand::rng()`, or the same seed won't give the same rota.

<!-- stage: stretch3 -->
The module needs two statics that work out their values the first time they're used. What in the standard library does that, and what does it want in place of `static ref NAME: TYPE = EXPR;`?

---

`std::sync::LazyLock`, from Toll booth: `LazyLock::new` takes a closure that makes the value, and one `LazyLock` can use another inside its closure. For `format`, look at `NaiveDate::format` on docs.rs: the feature it needs is named under it.

---

In `src/stretch3.rs`, the macro block goes and its two statics come out as ordinary `static` items, keeping their names and the expressions that make their values. `closed_notice` asks `is_closed` first, and `bool::then` is one way to turn the answer into an `Option`. The feature goes on the `chrono` line in `Cargo.toml`.
