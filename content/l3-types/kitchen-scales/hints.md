<!-- stage: core -->
Change the types first and the bodies second. Once every signature says `Grams` or `Millilitres`, the compiler gives you a to-do list: every line it complains about is a place where a unit has to be wrapped, unwrapped or put in the right place.

---

A tuple struct is built like a function call, `Grams(250)`, and its one field is read with `.0`, so `amount.0` is the `u32` inside. Arithmetic works on the `u32`s, not on the wrappers: unwrap, do the sum, wrap the answer. "Use of moved value" means the type isn't `Copy`; `#[derive(Clone, Copy)]` on the struct fixes that.

---

Start with the signatures of all six functions, then `scale_grams`, `scale_millilitres`, `water_weight`, `hydration` and `dough_weight`, whose bodies still do their sums on bare `u32`s: each needs its inputs unwrapped and its answer wrapped in the right unit. Leave `dough_summary` until last. The compiler stops on two of its calls, and the fix for each is in the argument list, not in the signature. Its `format!` needs the numbers rather than the wrappers.

<!-- stage: stretch1 -->
For each test that doesn't compile, read what the compiler says is missing. It names the exact trait it wants, and the derive line is how you ask for it.

---

`PartialEq` gives you `==` and `!=`. `Debug` gives you `{:?}`, which `assert_eq!` needs to print both sides when they differ. `PartialOrd` gives you `<`, `>`, `<=` and `>=`, comparing the field inside. For a struct with one field, all of these behave exactly as they would on the `u32`.

---

All five derives go on the one line above each struct. For `heaviest`, three pieces: `amounts.first()` to get a starting value, or `None` for an empty slice (`?` on an `Option` handles that); a `for` loop over the slice; and a `>` comparison that keeps the bigger amount. Copying an amount out of the borrowed slice is what `Copy` is for. Return the winner wrapped in `Some`.

<!-- stage: stretch2 -->
Ask what a derived `Default` would choose for each field of `Settings`. Is that the value the brief wants for every field?

---

`#[derive(Default)]` fills each field with its own type's default: `0` for a `u32`, `false` for a `bool`, and for a field of your own type, whatever that type's `Default` gives, which is why `Grams` needs it too. When one field needs something else, you write `impl Default for Settings` with a `fn default() -> Self` that builds the struct. `..Settings::default()` at the end of a struct literal fills in every field you didn't name.

---

`Default` belongs in the derive lines of `Grams` and `Millilitres`. On `Settings`, only `servings` needs something other than its type's zero, so that is the field your hand-written `impl Default for Settings` has to set; `tare` can take `Grams::default()`. In `impl Settings`, `net_weight` needs a subtraction that stops at zero (look at `saturating_sub` on `u32`), and `for_people` can hand the work to `scale_grams` with the book's servings as `from`.

<!-- stage: stretch3 -->
If anyone can write `Servings(0)`, a check in `new` proves nothing. What stops code outside the module from building one directly?

---

A tuple struct field without `pub` is private: other modules, the tests included, can't build `Servings(0)` or read `.0`. Code inside `lib.rs` still can, so `new` and the `scaled` methods are the only doors in and out. `new` returns a `Result`, so a caller who asks for zero has to deal with the error. `ZeroServings` is a unit struct: a type with no fields, used here as the error value.

---

`new` has two cases: zero gives `Err` with the unit struct in it, and anything else gives `Ok` with a `Servings` wrapping the count. `get` just hands back the number inside. Each `scaled` goes in its own `impl` block, `impl Grams` and `impl Millilitres`, and does the same sum as the matching `scale_` function, reading the number out of each `Servings`. Inside `lib.rs` the private field is still readable.
