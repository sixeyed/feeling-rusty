<!-- stage: core -->
```rust
/// Why a shipment can't be priced.
///
/// More reasons may be added in a minor release, so a `match` on this enum
/// outside the crate needs a `_` arm.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuoteError { /* ... */ }

/// ```compile_fail
/// use l8_shipping_rates::{QuoteOptions, Speed};
///
/// let options = QuoteOptions {
///     speed: Speed::NextDay,
///     cover_pence: 2_500,
/// };
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QuoteOptions { /* ... */ }

impl QuoteOptions {
    /// Returns these options with the speed changed to `speed`.
    #[must_use = "this returns new options, and leaves the original alone"]
    pub fn with_speed(mut self, speed: Speed) -> Self {
        self.speed = speed;
        self
    }

    /// Returns these options with the cover changed to `pence`.
    #[must_use = "this returns new options, and leaves the original alone"]
    pub fn with_cover(mut self, pence: u32) -> Self {
        self.cover_pence = pence;
        self
    }
}
```

`#[non_exhaustive]` is a promise about the future, so all of its effect is on other crates. Inside this one, the `Display` impl still matches every variant with no `_`, and `rates.rs` could still build `QuoteOptions` with a literal. That's why none of the usual tools can see it: a unit test is inside the crate. The integration tests can, because `tests/` is compiled as a separate crate, and so can a doc example, because rustdoc compiles each one as its own crate with the library linked in. A test can't assert that something fails to compile, but rustdoc's `compile_fail` can, which is why the lesson has an example as well as tests.

The test file's trick is the other way round: it makes the attribute's *absence* an error. A `_` arm after every variant is unreachable, which is only a warning, and `#![deny(unreachable_patterns)]` makes it one that stops the build.

`with_speed` and `with_cover` replace what the struct literal did, in one expression, and they keep working when a field is added, which a literal never could. Since they return a new value and change nothing else, `#[must_use]` turns a forgotten result into a warning. `QuoteOptions` is small, so taking `self` by value and handing it back costs next to nothing, and it's what lets the calls chain.

`std::io::ErrorKind` is the standard library's own non-exhaustive enum: every `match` on it has a `_` arm, and new kinds arrive in minor releases of Rust.

The catch is in the shops' code. These three callers were careful, but a published type has callers you'll never see, and for any of them who wrote a struct literal or an exhaustive `match`, this change breaks the build. Stretch 2 asks what that does to the version number.

<!-- stage: stretch1 -->
```rust
mod sealed {
    /// The supertrait that keeps [`Carrier`](super::Carrier) for this
    /// crate's own carriers. ...
    pub trait Sealed {}

    impl Sealed for super::Post {}
    impl Sealed for super::Courier {}
}

/// ...
///
/// ```compile_fail
/// use l8_shipping_rates::{Band, Carrier};
///
/// struct Van;
///
/// impl Carrier for Van {
///     fn name(&self) -> &'static str {
///         "van"
///     }
///
///     fn bands(&self) -> &'static [Band] {
///         &[]
///     }
///
///     fn tracked(&self) -> bool {
///         true
///     }
/// }
/// ```
pub trait Carrier: sealed::Sealed {
    fn name(&self) -> &'static str;
    fn bands(&self) -> &'static [Band];

    /// Whether the carrier gives each shipment a tracking number.
    fn tracked(&self) -> bool;

    fn price_pence(&self, grams: u32, options: &QuoteOptions) -> Result<u32, QuoteError> { /* ... */ }
}

impl Carrier for Post {
    // ...
    fn tracked(&self) -> bool {
        false
    }
}
```

The seal rests on a gap between two kinds of visibility. `Sealed` is `pub`, so it may appear in the bounds of `Carrier`, which is `pub`. But nobody outside can write its path, because `sealed` is private and `carrier` is too, so there's no `impl ... Sealed for` they can write, and so no `impl Carrier`. Calling the methods needs no such path: a shop with `use l8_shipping_rates::Carrier` can call `Post.tracked()`, and hold a `&dyn Carrier`.

Getting the visibility wrong fails both ways. A `pub mod sealed` at the crate's root, or a `pub use` of `Sealed`, makes it nameable, and then the trait isn't sealed at all. A `pub(crate) trait Sealed` does seal it, but the compiler warns with `private_bounds`; the pattern asks for `pub` on purpose.

The rustc error for your example even names the pattern: "`Carrier` is a "sealed trait"". That's the point of `tracked`: it has no default body, and on a trait anyone could implement, adding it would be a major change. On a sealed trait, the only implementations are this crate's own, so the next method like it can go out in a minor release.

The cost is that callers can't add carriers. That's a design decision, so say so in the docs, as the solution does. Where callers should implement a trait, don't seal it; give new methods default bodies instead, which the Cargo Book still files as "Possibly-breaking: adding a defaulted trait item", since a default can clash with a method of the same name from another trait. Sealing a trait that's already published is itself a breaking change for anyone who implemented it, which is why the Cargo Book says to seal a trait "when introducing" it, as this release does.

<!-- stage: stretch2 -->
```text
2.0.0
```

```rust
#[deprecated(
    since = "2.0.0",
    note = "use `Post.price_pence(grams, options)`, with the `Carrier` trait in scope"
)]
pub fn quote_pence(grams: u32, options: &QuoteOptions) -> Result<u32, QuoteError> {
    Post.price_pence(grams, options)
}

// tests/callers/mod.rs
#[expect(deprecated, reason = "the shops still call 1.4.0's function")]
fn bookshop_checkout(grams: u32, next_day: bool) -> Result<u32, QuoteError> { /* ... */ }
```

Against what 1.4.0 published, entry by entry:

- `Carrier`, `Post`, `Courier` and `Band` are new: "Minor: adding new public items". `tracked` is part of the new trait, and sealing a brand-new trait breaks nobody.
- `with_speed` and `with_cover` are new methods on a type 1.4.0 had: "Possibly-breaking change: adding any inherent items". A caller with a trait of their own that has a `with_speed` method, implemented for `QuoteOptions`, could see the call resolve to the new method instead. That's unlikely enough to call it minor here, as the chapter allows.
- Deprecating `quote_pence`: "Minor: introducing new lints". The warning is the `deprecated` lint, and a build only fails on it if it denies warnings.
- Reading each rate card once changes nothing a caller can see.
- The MSRV stays at 1.75, so nothing there.
- `QuoteError` and `QuoteOptions` made `#[non_exhaustive]`: "Major: adding non_exhaustive to an existing enum, variant, or struct with no private fields". Any shop that built `QuoteOptions` with a struct literal, or matched every variant of `QuoteError`, stops compiling.

One major change makes the release major, so 1.4.0 becomes 2.0.0. 1.5.0 reads the list as "mostly additions", and 2.4.0 forgets that the lower numbers go back to 0. A shop on `"1.4"` won't be moved to 2.0.0 by `cargo update`; each moves when it's ready, and finds the old function still there. The Cargo Book's advice is to mark `#[non_exhaustive]` "when first introducing" a type, and this is why: done then, it's free.

Why deprecate in a major release, when removing would be allowed? Because a removal nobody was warned about is a surprise. The Cargo Book's mitigation is to deprecate first, and remove "at a later date in a SemVer-breaking release", here 3.0.0. rustc doesn't check `since`; it's for the reader.

`cargo-semver-checks` compares a crate's public API against its last published version and reports changes like these automatically; many projects run it in CI before a release.

<!-- stage: stretch3 -->
```rust
use std::sync::OnceLock;

static POST_BANDS: OnceLock<Vec<Band>> = OnceLock::new();

static COURIER_BANDS: OnceLock<Vec<Band>> = OnceLock::new();

/// Post's bands, read from its table the first time they're asked for.
pub(crate) fn post_bands() -> &'static [Band] {
    POST_BANDS.get_or_init(|| read_table(POST_TABLE))
}

/// The courier's bands, read from its table the first time they're asked for.
pub(crate) fn courier_bands() -> &'static [Band] {
    COURIER_BANDS.get_or_init(|| read_table(COURIER_TABLE))
}
```

`LazyLock` is `OnceLock` with the recipe attached. With `OnceLock`, the recipe moves to the place that asks for the value, which here is one function per card, so nothing is lost: each card is still read once, by whichever call comes first, and every call after gets the same slice. `get_or_init` is safe to call from several threads at once, and only one of them runs the closure.

`rust-version` is checked by cargo against the toolchain, and nothing else. Clippy's `incompatible_msrv` fills part of the gap: it knows the release in which each standard library item became stable, from the `#[stable]` attribute the standard library carries, and compares it with your MSRV. It doesn't know about language features, so an `#[expect]`, stable since 1.81, in code that must build on 1.75 needs another check. That's why projects that take an MSRV seriously also run their tests on that exact toolchain in CI, which `cargo-msrv` helps find and verify; this course can't install one, so clippy stands in.

Raising `rust-version` would also have been honest, if declared: the Cargo Book files it under "Possibly-breaking", and recommends treating it as a minor change. But a library that keeps its MSRV low serves the shops still on an older Rust, and here keeping it cost two lines.

The rest of the stage is the release checklist the level has built: formatted (Weather station), clippy-clean under the crate's own `[lints]` table (Pet hotel), every public item documented (Planting plan), `#[must_use]` where a result is the point (Coffee cart), and every example compiling, or failing to, as it says.
