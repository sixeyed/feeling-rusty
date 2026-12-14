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

The one to think about is `syrups`: the builder needs somewhere to keep them that a second call can add to rather than replace, and `build` hands it on to the `Order`. In `name`, what's stored must be a `String`, and the parameter isn't one yet. In `price`, milk and syrups are two more amounts beside the three it adds now.

<!-- stage: stretch2 -->
The brief names two places for the attribute. Put it on both before you look for the bug, then build: the compiler knows where it is.

---

`#[must_use]`, or `#[must_use = "..."]` with a message, goes on the line above `pub struct OrderBuilder` and above `pub fn larger`, beside any derive or doc comment. `cargo clippy --all-targets -- -D warnings` runs the same check as the runner, and shows both your warnings and any expectation in the test file still unfulfilled.

---

The warning points at a line in `happy_hour`. Read that line as the compiler does: `larger` hands back a value, and that value has to go somewhere the rest of the function will use it. `let _ =` is the one change that makes the warning go away and leaves the bug.

<!-- stage: stretch3 -->
Most of the traits cost one word each in a `derive`. Which ones can't be derived, because only you know what the text should be?

---

`#[derive(Default)]` needs `#[default]` on one variant of an enum. `fmt::Display` writes into the formatter with `write!`. `str::eq_ignore_ascii_case` compares two names without caring about case. A `Display` for `Size` lets the ticket's format string use the size just as it uses the drink.

---

On `Drink`, keep the six names in one place, `as_str`, and let `Display` and `from_str` both lean on it, so the two can't disagree; `from_str` then only has the brief's rule about case and its error to add. On `Order`, the getters and `into_builder` all read the fields that `build` filled, and `into_builder` is the one that can take them rather than copy them.
