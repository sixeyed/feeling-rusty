Kittiwake Software builds online checkouts for small shops, and publishes `l8-shipping-rates`, the library its checkouts use to price delivery. Version 1.4.0 is out, and three shops' checkouts depend on it: a bookshop, a plant nursery and a cheese maker. The next release is half-built on the main branch, and `CHANGES.md` lists what's going into it. This capstone is about the release: give the library's types room to grow, keep its new trait for its own carriers, decide the version number by cargo's rules, and keep its promise about the oldest Rust it builds on, so that none of the shops is broken by it.

The crate is a library in modules: `carrier` (the `Carrier` trait, `Band`, and the two carriers, `Post` and `Courier`), `error` (`QuoteError`), `options` (`QuoteOptions` and `Speed`) and `rates` (the rate cards, private), with the public items brought out in `src/lib.rs` by `pub use`, as Inventory CLI did. `cargo doc --open` shows what a caller sees. A price is worked out like this:

- The rate card is a list of bands, lightest first. The price is the first band the weight fits in: `Post` charges 85p up to 100 g, 155p up to 750 g, and so on up to 20 kg. `Courier` takes up to 30 kg.
- `Speed::NextDay` adds 250p. Cover against loss adds 1p for each 100p of cover, or part of 100p.
- 0 g is `QuoteError::Unweighed`, a weight over the heaviest band is `QuoteError::TooHeavy`, and cover over `MAX_COVER_PENCE` (£500) is `QuoteError::CoverTooHigh`, checked in that order.

So 500 g by post, next day, with £25.50 of cover, is 155 + 250 + 26 = 431p.

Two things in `tests/` are new. `tests/callers/mod.rs` is the shops' code: a copy of how each of their checkouts calls 1.4.0. Every stage's test file starts with `mod callers;`, so the shops' tests run with every stage, and a change that would stop their code compiling, or change an answer, fails whichever stage you're on. Leave its code alone; stretch 2 asks you to add two attributes to it, and that's all. `tests/source/mod.rs` has helpers that read `src/` as text, for what no compiler check can see from outside the crate, as Planting plan's did.

`Cargo.toml` already has a `[lints]` table, as Pet hotel taught: `missing_docs` at `warn`, `unsafe_code` at `forbid`, and clippy's `pedantic` group at `warn`, with `must_use_candidate` allowed. Nothing holds you to it until the last stage, which runs `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` over the whole crate, tests included, as a release would.

<!-- stage: core -->
Both `QuoteError` and `QuoteOptions` were published in 1.4.0, and both will grow. The team already has a fourth reason a quote can fail in mind, and a third option, a signature on delivery. As things stand, either would break somebody. A shop that matches on every `QuoteError` variant stops compiling when a variant is added (E0004, "non-exhaustive patterns"), and a shop that builds `QuoteOptions` with a struct literal stops compiling when a field is added (E0063, "missing field"). The Cargo Book's SemVer chapter lists both as major changes: "Major: adding new enum variants (without non_exhaustive)" and "Major: adding a public field when no private field exists".

`#[non_exhaustive]` makes room for them now. It says that more may come, and it changes what code *outside* the crate may write:

- On an enum, a `match` outside the crate must have a `_` arm, even if it names every variant there is today.
- On a struct, code outside the crate can't build it with a struct literal, `..Default::default()` included, and a pattern that takes it apart needs `..`. It can still read the public fields, and set them on a value it already has.

Inside the crate nothing changes: the crate's own `match` on `QuoteError`, in its `Display` impl, still needs no `_`. Here it is on a library that isn't this one:

```rust
#[non_exhaustive]
pub enum Fare { Single, Return }

#[non_exhaustive]
pub struct Ticket { pub fare: Fare, pub railcard: bool }

// in another crate
match fare { Fare::Single => 1, Fare::Return => 2, _ => 0 }   // the _ is now required
let ticket = Ticket { fare: Fare::Return, railcard: true };     // no longer compiles
```

Do three things:

1. Mark `QuoteError` and `QuoteOptions` `#[non_exhaustive]`.
2. Give callers a way to build options in one expression, now that a struct literal is gone. Add two methods to `QuoteOptions`, each of which takes the options by value and hands them back changed, like Coffee cart's builder methods, so they chain after `QuoteOptions::default()`:

   ```rust
   impl QuoteOptions {
       pub fn with_speed(self, speed: Speed) -> Self
       pub fn with_cover(self, pence: u32) -> Self
   }
   ```

   ```rust
   let options = QuoteOptions::default().with_speed(Speed::NextDay).with_cover(2_550);
   Post.price_pence(500, &options)   // Ok(431)
   ```

   Give each one a doc comment and `#[must_use]`: a call to `with_speed` on a line of its own changes nothing, just as a builder made and dropped did nothing in Coffee cart. The tests don't check either, but stretch 3's clippy check does.
3. Add an example marked `compile_fail` to `QuoteOptions`'s docs, showing what a caller can no longer write: a struct literal that builds `QuoteOptions` and names both its fields, `speed` and `cover_pence`. Import every type it uses, `Speed` included, so that the struct literal is the only thing wrong with it.

A `compile_fail` example, which you met in Planting plan, passes if it doesn't compile. It can show the attribute at work because rustdoc compiles each example as a crate of its own that uses the library from outside, as a shop would; inside the crate the same code would compile. But it passes if the code fails to compile for *any* reason, a typo included, so check yours: take `compile_fail` off, run `cargo test --doc`, and make sure the error is **E0639** "cannot create non-exhaustive struct using struct expression", then put it back. You may see an error code written after the attribute, as in `compile_fail,E0639`: on stable Rust, rustdoc accepts it and doesn't check it.

A second `compile_fail` example, a `match` on `QuoteError` that names every variant and has no `_` arm, is a good idea too (its error is **E0004** "non-exhaustive patterns: `&_` not covered"), but nothing checks for it.

The shops' code passes before and after, because its authors were careful: they build options with `QuoteOptions::default()` and set the fields they want, and the nursery's `match` already has a `_` arm. Not every caller of a published library is that careful, and stretch 2 comes back to that.

What this stage needs:

- the tests, which include the shops' tests. `tests/core.rs` starts with `#![deny(unreachable_patterns)]` and has a `match` that names all three variants and then has a `_` arm. On an exhaustive enum that `_` can never be reached, so until `QuoteError` is `#[non_exhaustive]` the file stops with "unreachable pattern", "no value can reach this". Until the methods exist, it stops with **E0599** "no method named `with_speed` found for struct `QuoteOptions` in the current scope", and the same for `with_cover`. Two tests read `src/` as text: one checks that `pub struct QuoteOptions` carries `#[non_exhaustive]`, and one that an example marked `compile_fail` builds `QuoteOptions` with a struct literal naming `speed` and `cover_pence`, and imports `QuoteOptions` and `Speed` (with a `use`, a glob, or a path such as `l8_shipping_rates::Speed`).
- `cargo test --doc`, with every example passing. If `QuoteOptions` isn't `#[non_exhaustive]`, your example compiles, and rustdoc says "Test compiled successfully, but it's marked `compile_fail`."

<!-- stage: stretch1 -->
The `Carrier` trait is new in this release, so nobody has used it yet:

```rust
pub trait Carrier {
    fn name(&self) -> &'static str;
    fn bands(&self) -> &'static [Band];
    fn price_pence(&self, grams: u32, options: &QuoteOptions) -> Result<u32, QuoteError>   // provided
}
```

As it stands, any crate can implement it for a type of its own. Then every method the team adds to it later is a major change, because each crate that implemented the trait stops compiling until it writes the method too: "Major: adding a non-defaulted trait item", in the Cargo Book. The shops aren't meant to add carriers: Kittiwake negotiates the rates. So the trait should be one that other crates can use, and hold as `&dyn Carrier`, but can't implement. That's a *sealed* trait, and the Rust API Guidelines show how (C-SEALED): give it a supertrait that no other crate can name.

```rust
mod private {
    pub trait Sealed {}

    impl Sealed for super::Tram {}
    impl Sealed for super::Bus {}
}

pub trait Vehicle: private::Sealed {
    fn seats(&self) -> u32;
}
```

`Vehicle: private::Sealed` makes `Sealed` a supertrait: a type must implement `Sealed` before it can implement `Vehicle`. `Sealed` is `pub`, so it can appear in the bounds of a public trait, but its module isn't, so no code outside the crate can name it, and so none can implement it. Declare it without `pub`, or as `pub(crate)`, and the compiler warns: "trait `Sealed` is more private than the item `Vehicle`", from the lint `private_bounds`. A trait that's `pub` inside a module that isn't is the pattern.

Seal `Carrier` this way, implementing the supertrait for `Post` and `Courier`. Put the module where you like, as long as it isn't `pub` and nothing brings `Sealed` out with a `pub use`.

Then add the method the team wants next, with no default body, to see what sealing bought:

```rust
fn tracked(&self) -> bool;   // whether the carrier gives each shipment a tracking number
```

`Post` isn't tracked and `Courier` is. Give it a doc comment, as the other methods have.

And show the seal working, with an example marked `compile_fail` in `Carrier`'s docs: a type of the example's own, with an `impl Carrier for` it that writes all three required methods, `name`, `bands` and `tracked`, so that the seal is the only thing wrong with it. No code outside the crate can make a `Band`, so `bands` can return `&[]`. Import `Carrier` and `Band`, so that a missing import isn't what stops it compiling. Check the reason as in core: with `compile_fail` taken off, the error is **E0277** "the trait bound `Van: l8_shipping_rates::carrier::private::Sealed` is not satisfied", with your type and module in it, and a note that "`Carrier` is a "sealed trait"".

What this stage needs:

- the tests. Until `tracked` exists they stop with **E0599** "no method named `tracked` found for struct `Post` in the current scope". Two tests read `src/` as text. One checks that `Carrier` has a supertrait declared `pub trait`, in a module that isn't `pub` (counting `src/carrier.rs` as the module `carrier`, which `lib.rs` declares without `pub`), and not brought out by a `pub use` that names it, names the `pub` module it's in, or globs the module above. The other checks that an example marked `compile_fail` writes `impl ... Carrier for` with `fn name`, `fn bands` and `fn tracked` in it, and imports `Carrier` and `Band`.
- `cargo test --doc`, with every example passing. If `Carrier` isn't sealed, your example compiles, and fails as in core.

<!-- stage: stretch2 -->
Time to number the release. A version is three numbers, MAJOR.MINOR.PATCH, and cargo reads them as a promise. A shop's `Cargo.toml` says `l8-shipping-rates = "1.4"`, which cargo takes to mean `>=1.4.0, <2.0.0`: `cargo update` will give them 1.4.1 or 1.5.0 without asking, and will never give them 2.0.0. So a release that could stop some caller's code compiling must go out under a new major version, which callers move to when they choose, and one that only adds things is a minor version. Breaking nobody doesn't mean changing nothing: it means the number tells cargo the truth.

The Cargo Book's chapter "SemVer Compatibility" lists changes by kind, each headed "Major:", "Minor:" or "Possibly-breaking:". Read `CHANGES.md`, and find the heading that fits each entry under "Unreleased". The version number of the release is decided by its biggest change, judged against what 1.4.0 published, not against what was on the main branch last week. When the major number goes up, the minor and patch numbers go back to 0; when the minor number goes up, the patch number goes back to 0.

Write the version you choose in a new file, `RELEASE.txt`, in the crate's folder beside `Cargo.toml`: just the number, as three numbers with dots and no `v`, the way `Cargo.toml` writes a version, such as `3.1.4`. Then set `version` in `Cargo.toml` to the same number.

One entry in `CHANGES.md` is yours to carry out: deprecate `quote_pence`. It's 1.4.0's function, from before there was more than one carrier, and the release keeps it, working as it always has, so that the shops can move to `Post.price_pence` when they're ready. Removing it would stop their code compiling, so it's deprecated instead:

```rust
#[deprecated(since = "4.2.0", note = "use `Kettle::boil`, which takes the temperature")]
pub fn boil_water() { /* ... */ }
```

Every call to a deprecated item, and every `use` that names it, gets a warning with the note in it. The attribute changes nothing else: the function still compiles and runs. Deprecate `quote_pence` with `since` set to your new version, and a `note` that tells a caller what to call instead, naming `price_pence`.

The warning reaches the shops' code too: "use of deprecated function `l8_shipping_rates::quote_pence`", then a colon and your note. It's only a warning, so their builds go on working. But `tests/callers/mod.rs` calls the old function on purpose, to prove that 1.4.0's code still builds, so mark each of the two functions in it that call `quote_pence` with `#[expect(deprecated, reason = "...")]`, as Pet hotel marked its exceptions. Nothing in this stage fails without them; stretch 3's clippy check would.

When you're done, rename the "Unreleased" heading in `CHANGES.md` to the version, as a release would. Nothing checks that.

What this stage needs:

- the tests. `tests/stretch2.rs` starts with `#![deny(unfulfilled_lint_expectations)]`, and one of its tests calls `quote_pence` under `#[expect(deprecated)]`, so until `quote_pence` is deprecated the file stops with "this lint expectation is unfulfilled". If `quote_pence` were removed, it and the shops' code would stop with **E0425** "cannot find function `quote_pence` in crate `l8_shipping_rates`". Other tests check that `Cargo.toml`'s version is the one in `RELEASE.txt`, and read `src/` as text to check that `quote_pence`'s `#[deprecated]` has `since` set to that version, and a `note` that mentions `price_pence`.
- the version in `RELEASE.txt`. The check compares the whole file, ignoring spaces at either end.

<!-- stage: stretch3 -->
`Cargo.toml` says `rust-version = "1.75"`. That's the crate's MSRV, its minimum supported Rust version: a promise that the library builds on Rust 1.75 and later. Cargo keeps one half of it: on an older toolchain, it stops with an error rather than trying. The other half is yours: nothing stops the code using something newer than 1.75, and then the promise is broken for anyone still on 1.75, who gets a compile error from inside your crate.

The release broke it. "Each rate card is read from its table once" was done with `std::sync::LazyLock`, as in Toll booth and Rota, and `LazyLock` has only been stable since Rust 1.80.

Nothing in this course installs Rust 1.75, so you can't build with it to see. Clippy stands in for it: its lint `incompatible_msrv`, in the `suspicious` group and on by default, reads `rust-version` from `Cargo.toml` and reports each item of the standard library the code uses that's newer than that. Run `cargo clippy --all-targets -- -D warnings` now, and it reports six errors in `src/rates.rs`, three for each static:

```text
error: current MSRV (Minimum Supported Rust Version) is `1.75.0` but this item is stable since `1.80.0`
error: current MSRV (Minimum Supported Rust Version) is `1.75.0` but this item is stable in a `const` context since `1.80.0`
```

Keep the promise by rewriting the two statics with `std::sync::OnceLock`, which has been stable since 1.70. Toll booth used one: it starts empty, `OnceLock::new` can make a `static`, and `get_or_init` fills it the first time it's called and lends out what it holds every time. The rate cards must still be read once and kept: `bands` returns the same slice every time it's called, and a test checks that.

Some ways round the lint skip the lesson. Raising `rust-version` to 1.80 breaks the promise instead of keeping it (the Cargo Book calls that "Possibly-breaking: changing the minimum version of Rust required"). Allowing the lint, with `#[allow(clippy::incompatible_msrv)]` or in `[lints.clippy]`, or giving clippy a different MSRV, with `#[clippy::msrv]` or an `msrv` in a `clippy.toml`, only stops clippy telling you. None of them passes.

The lint doesn't check test code: clippy has a setting, `check-incompatible-msrv-in-tests`, which is off unless you turn it on. The tests couldn't build on 1.75 anyway, since they use `#[expect]`, which needs Rust 1.81, and that's a language feature, which the lint wouldn't report even there: it only knows when each standard library item became stable. The promise is about the library the shops build.

Then finish as a release would: formatted, clippy-clean, and every example passing. Clippy now holds everything the earlier stages added to the crate's `[lints]` table, so you may meet:

- "missing documentation for a method", from `missing_docs`, for `with_speed`, `with_cover` or `tracked` without a doc comment. A trait in a private module, such as `Sealed`, isn't one other crates can see, so it doesn't need one.
- "missing `#[must_use]` attribute on a method returning `Self`", from pedantic's `return_self_not_must_use`, on `with_speed` or `with_cover`.
- "use of deprecated function `l8_shipping_rates::quote_pence`", in `tests/callers/mod.rs`, if stretch 2's `#[expect]`s aren't there.
- "trait `Sealed` is more private than the item `Carrier`", if your supertrait isn't `pub`.

What this stage needs:

- the tests: `rust-version` is still 1.75; no file under `src/` uses `LazyLock` or names `incompatible_msrv` or `msrv`, comments aside; `Cargo.toml` doesn't contain `incompatible_msrv` or `incompatible-msrv` anywhere, and since that's read as text, a `#` comment naming the lint counts too; no `clippy.toml` or `.clippy.toml` sets an `msrv` key; each carrier's `bands` is the same slice every time; and the prices haven't changed;
- `src/rates.rs` has no `LazyLock` left, comments aside. This is a check of its own, not a test, and the runner shows it as its own row, "Read the rate cards without LazyLock, which needs Rust 1.80". It reads only that file; the tests' rule covers the rest of `src/`;
- `cargo test --doc`;
- `cargo fmt --check`;
- `cargo clippy --all-targets -- -D warnings`, last.
