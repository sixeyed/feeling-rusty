<!-- stage: core -->
Two things move together through the week: the day, which goes forward one at a time, and the person, who goes through the list and back to its start. How would you step through each one, and how would you pair them up?

---

`chrono` can hand you the days after a date one at a time, or add a number of `Days` to a date. For the staff, look at the remainder operator `%`, or at the iterator adapter that goes round a list again and again. Whichever you pick, find out what it does with an empty list.

---

It's all in `week_of_shifts`: a loop or an iterator over the seven days that picks each day's person from where that day comes in the week. The case to decide first is no staff at all: `%` by zero panics, and some ways of going round a list simply stop, so know which yours does before the last test tells you.

<!-- stage: stretch1 -->
Three of these functions ask `chrono` a question about a date, and one writes text. For `monday_of`: how far back is the Monday from any given day, and what if going back that far falls off the start of the calendar?

---

`NaiveDate::parse_from_str` with a pattern of `%Y`, `%m` and `%d`. `Datelike::weekday` gives a `Weekday`, and its `num_...` and `number_...` methods each number the week differently: which of them makes a Monday 0? Taking `Days` away has a form that returns an `Option` where `-` would panic. `{}` on a `NaiveDate` already writes it the way `parse_day` reads it.

---

`parse_day` is one call to `chrono`. In `monday_of`, the answer comes from a checked subtraction, which is what turns a date too early for a Monday into `None` without your writing a test for it. `is_weekend` compares the weekday with two of `Weekday`'s variants. `rota_text` builds its `String` in a loop over the shifts, and asks `is_weekend` about each.

<!-- stage: stretch2 -->
Of the brief's three rules, which is the hardest to keep once the order is random? Think about what chance could do to two days next to each other.

---

`rand::seq::SliceRandom` has `shuffle`, which puts a slice in a random order in place, using the generator you pass it.

---

It all happens in `shuffled_week`. Whatever you make random, the randomness must come only from the `rng` parameter: a call to `rand::rng()` gives a fair rota, but a different one for the same seed, and the tests catch that.

<!-- stage: stretch3 -->
The module needs two statics that work out their values the first time they're used. What in the standard library does that, and what does it want in place of `static ref NAME: TYPE = EXPR;`?

---

`std::sync::LazyLock`, from Toll booth: `LazyLock::new` takes a closure that makes the value, and one `LazyLock` can use another inside its closure. For `format`, look at `NaiveDate::format` on docs.rs: the feature it needs is named under it.

---

In `src/stretch3.rs`, the macro block goes and its two statics come out as ordinary `static` items, keeping their names and the expressions that make their values. `closed_notice` builds on `is_closed`. The feature goes on the `chrono` line in `Cargo.toml`.
