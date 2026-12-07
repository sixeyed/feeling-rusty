<!-- stage: core -->
Change the types first and the bodies second. Once every signature says `Grams` or `Millilitres`, the compiler gives you a to-do list: every line it complains about is a place where a unit has to be wrapped, unwrapped or put in the right place.

---

A tuple struct is built like a function call, `Grams(250)`, and its one field is read with `.0`, so `amount.0` is the `u32` inside. Arithmetic works on the `u32`s, not on the wrappers: unwrap, do the sum, wrap the answer. "Use of moved value" means the type isn't `Copy`; `#[derive(Clone, Copy)]` on the struct fixes that.

---

`scale_grams` becomes `Grams(amount.0 * to / from)`, and `scale_millilitres` is the same with `Millilitres`. `water_weight` is `Grams(water.0)`: the one place a volume legitimately turns into a weight. `hydration` can use `water_weight(water).0 * 100 / flour.0`. In `dough_summary`, the compiler stops at `dough_weight(flour, salt, water)` and `hydration(water, flour)`: put the arguments in the order the signatures ask for. In the `format!`, write `flour.0` and friends as separate arguments after the string, since `{flour.0}` isn't allowed inside the braces.

<!-- stage: stretch1 -->
For each test that doesn't compile, read what the compiler says is missing. It names the exact trait it wants, and the derive line is how you ask for it.

---

`PartialEq` gives you `==` and `!=`. `Debug` gives you `{:?}`, which `assert_eq!` needs to print both sides when they differ. `PartialOrd` gives you `<`, `>`, `<=` and `>=`, comparing the field inside. For a struct with one field, all of these behave exactly as they would on the `u32`.

---

Put `#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]` on both structs. For `heaviest`, start with the first element, or return `None` if there isn't one: `let mut most = *amounts.first()?;` copies it out of the slice, which only works because `Grams` is `Copy`. Then loop over the slice and replace `most` whenever an amount is bigger. Finish with `Some(most)`.

<!-- stage: stretch2 -->
Ask what a derived `Default` would choose for each field of `Settings`. Is that the value the brief wants for every field?

---

`#[derive(Default)]` fills each field with its own type's default: `0` for a `u32`, `false` for a `bool`, and for a field of your own type, whatever that type's `Default` gives, which is why `Grams` needs it too. When one field needs something else, you write `impl Default for Settings` with a `fn default() -> Self` that builds the struct. `..Settings::default()` at the end of a struct literal fills in every field you didn't name.

---

Add `Default` to the derives on `Grams` and `Millilitres`. On `Settings`, derive only `Debug, PartialEq` and write `impl Default for Settings { fn default() -> Self { Settings { servings: 4, tare: Grams::default() } } }`. In `impl Settings`, `net_weight` is `Grams(reading.0.saturating_sub(self.tare.0))`, and `for_people` is `scale_grams(amount, self.servings, people)`. Clippy objects to a hand-written `Default` that does what a derive would, so keep the derived one on the amount types.

<!-- stage: stretch3 -->
If anyone can write `Servings(0)`, a check in `new` proves nothing. What stops code outside the module from building one directly?

---

A tuple struct field without `pub` is private: other modules, the tests included, can't build `Servings(0)` or read `.0`. Code inside `lib.rs` still can, so `new` and the `scaled` methods are the only doors in and out. `new` returns a `Result`, so a caller who asks for zero has to deal with the error. `ZeroServings` is a unit struct: a type with no fields, used here as the error value.

---

`new`: `if count == 0 { Err(ZeroServings) } else { Ok(Servings(count)) }`. `get` returns `self.0`. Add an `impl Grams` block with `scaled` returning `Grams(self.0 * to.0 / from.0)`, and the same in an `impl Millilitres` block. Inside `lib.rs` you can read `from.0` even though the field is private.
