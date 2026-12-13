<!-- stage: core -->
Inside the crate, `#[non_exhaustive]` changes nothing you'll see, so the evidence that it's on comes from code that uses the crate from outside: the test file, and your own example. And once a struct literal is off the table, what can a caller write instead, in one expression?

---

The attribute goes on the line above each type, beside its `derive`. Methods that take `mut self`, change one field and return `self` chain like Coffee cart's builder methods, and `#[must_use]` takes an optional message, as it did there. The example is a fenced block marked `compile_fail` in the `///` lines above `QuoteOptions`, using the crate by its name, `l8_shipping_rates`, as a shop would.

---

In `src/error.rs` and `src/options.rs`, the attribute sits above `pub enum QuoteError` and `pub struct QuoteOptions`. The two methods go in a new `impl QuoteOptions` block in `src/options.rs`, each with a summary line and an attribute. For the example, write the struct literal you'd have written against 1.4.0, with both fields named, then take `compile_fail` off for one run to see that E0639 is the only thing stopping it.

<!-- stage: stretch1 -->
Who must be able to name a trait to implement it, and who only needs to call its methods? Sealing works by making one of those possible without the other.

---

A supertrait (`trait Carrier: Something`) is a trait a type must implement first. Make `Something` a `pub trait` in a module that isn't `pub`, as the API Guidelines' C-SEALED pattern does, and implement it for the crate's own two carriers.

---

In `src/carrier.rs`, add a small private module above the trait holding the supertrait and its two `impl`s, then add it as a bound on `pub trait Carrier`. `tracked` is one more required method in the trait and one more method in each of the two `impl Carrier` blocks. For the example, start from the `impl` you'd write if the trait weren't sealed, with all three required methods, and check with `compile_fail` off that the only error is E0277 about the supertrait.

<!-- stage: stretch2 -->
Judge each entry in `CHANGES.md` against what 1.4.0 published. Something new in this release can't break anyone; a change to something the shops already had might break some shop, even if not these three.

---

The Cargo Book's "SemVer Compatibility" chapter has a heading for each kind of change, and its "Mitigation strategies" are worth reading too. Look for the entries that touch `QuoteError`, `QuoteOptions` and `quote_pence`, and for what core did to them. The `#[deprecated]` attribute takes `since` and `note`, both as strings.

---

The release's number comes from its biggest change, and the brief says which numbers go back to 0 when one goes up; write it in `RELEASE.txt` and in `Cargo.toml`'s `version`. The attribute goes above `pub fn quote_pence` in `src/lib.rs`, with `since` matching that version. In `tests/callers/mod.rs` the attribute goes above each of the two shop functions whose bodies call `quote_pence`.

<!-- stage: stretch3 -->
The problem isn't that the rate cards are kept in statics, or read on first use. It's which type does the waiting, and when it became part of Rust.

---

`std::sync::OnceLock` has been stable since 1.70, and Toll booth used it: `OnceLock::new` makes an empty cell, and `get_or_init` fills it once and lends out a reference to what's in it.

---

In `src/rates.rs`, the two statics keep their names and change type, and their starting value is an empty cell; the work that `LazyLock::new` was given moves into `post_bands` and `courier_bands`, which hand back what the cell holds. Then run `cargo fmt` and `cargo clippy --all-targets -- -D warnings`, and work down the list, which may reach back to what you added in earlier stages.
