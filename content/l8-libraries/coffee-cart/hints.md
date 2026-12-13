<!-- stage: core -->
What does the builder have to remember between `Order::builder()` and `build()`? Some choices have a default from the start, and some have nothing at all until they're given. A setter's only job is to remember; all the checking happens in one place.

---

An `Option<Drink>` can say "no drink yet" until `drink` is called, while a size and a number of shots can start at their defaults. `Option::ok_or` turns a `None` into the `Err` of your choice, ready for `?`, and `str::trim` shows whether a name is only spaces.

---

Each setter has the shape of the banner's `colour` in the brief. The work is in `build`: take the brief's four rules in the brief's order, each one that fails leaving at once with its own error, and make the `Order`, moving the builder's fields into it, only once every rule has passed. How many shots a cup holds is a fact about `Size`, so it can be a small method there.

<!-- stage: stretch1 -->
Two of the changes are new parameter types, and each setter's body then has one more thing to do. The third is new state that has to travel from the builder through `build` to `price`.

---

`Into::into` makes the `String`. A `Vec` has `extend`, which takes anything that implements `IntoIterator`, though a `for` loop does the same job. A `match` on `Milk` gives each milk its extra cost.

---

In `name`, convert before you store. In `syrups`, the builder keeps a `Vec<Syrup>` that starts empty and grows with each call, so a second call adds rather than replaces, and `build` moves it into the `Order`. `price` gains two more amounts beside the three it has, the syrups' worked out from how many there are.

<!-- stage: stretch2 -->
The brief names three places for the attribute. Put it on all three before you look for the bug, then build: the compiler knows where it is.

---

`#[must_use = "..."]` goes on the line above `pub struct OrderBuilder`, `pub fn build` and `pub fn larger`, beside any derive or doc comment. `build` needs the form with a message, or clippy's `double_must_use` objects. `cargo clippy --all-targets -- -D warnings` runs the same check as the runner.

---

The warning points into `happy_hour`, at a line that asks for the larger size and then ignores the answer. The fix is there: keep what `larger` returns, and choose that size for the order, not the one that came in. `let _ =` is the one change that makes the warning go away and leaves the bug.

<!-- stage: stretch3 -->
Most of the traits cost one word each in a `derive`. Which ones can't be derived, because only you know what the text should be?

---

`#[derive(Default)]` needs `#[default]` on one variant of an enum. `fmt::Display` writes into the formatter with `write!`. `str::eq_ignore_ascii_case` compares two names without caring about case. A `Display` for `Size` lets the ticket's format string use the size just as it uses the drink.

---

Keep one list of the six drinks' names, in `as_str`, and have both `Display` and `from_str` use it. The hardest is `from_str`: it goes through the drinks until one's name matches the text, and only when none does is it `UnknownDrink`, holding the text it was given. `into_builder` is `build` in reverse: it fills a builder's fields from the order's, moving them rather than copying.
