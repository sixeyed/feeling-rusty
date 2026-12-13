# Changes

What changed in each release of `l8-shipping-rates`. The version numbers follow semantic versioning, as cargo reads it.

## Unreleased

Everything below goes out in the next release.

- Added the `Carrier` trait, for a company that delivers shipments, and two carriers that implement it: `Post`, which prices exactly as `quote_pence` always has, and `Courier`, which is new. A carrier has a rate card, `Carrier::bands`, made of `Band`s, and prices a shipment with `Carrier::price_pence`.
- Added `Carrier::tracked`, which says whether a carrier gives each shipment a tracking number.
- `Carrier` is sealed: other crates can call its methods and hold a `&dyn Carrier`, but can't implement it.
- `QuoteError` is marked `#[non_exhaustive]`, so that a later release can add a reason a quote fails.
- `QuoteOptions` is marked `#[non_exhaustive]`, so that a later release can add an option. Added `QuoteOptions::with_speed` and `QuoteOptions::with_cover`, which build options in one expression.
- Deprecated `quote_pence`, in favour of `Post`'s `Carrier::price_pence`. It still works, and gives the same answers.
- Each rate card is read from its table once, the first time it's needed, rather than for every quote.
- The minimum supported Rust version is still 1.75.

## 1.4.0

- Added `MAX_COVER_PENCE`, a name for the most cover a quote can include. The limit, £500, is the one quotes have always had.
- Fixed: a shipment of exactly 750 g was priced in the band above.

