use crate::rates;
use crate::{QuoteError, QuoteOptions};

/// One band of a carrier's rate card: the price for anything up to a weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    pub(crate) up_to_grams: u32,
    pub(crate) pence: u32,
}

impl Band {
    /// The heaviest shipment this band covers, in grams.
    pub fn up_to_grams(self) -> u32 {
        self.up_to_grams
    }

    /// The price of a shipment in this band, in pence.
    pub fn pence(self) -> u32 {
        self.pence
    }
}

mod sealed {
    /// The supertrait that keeps [`Carrier`](super::Carrier) for this
    /// crate's own carriers. It's public, so it can be a bound on a public
    /// trait, but its module isn't, so no other crate can name it.
    pub trait Sealed {}

    impl Sealed for super::Post {}
    impl Sealed for super::Courier {}
}

/// A company that delivers shipments, with its rate card.
///
/// The crate's carriers are [`Post`] and [`Courier`]. The trait is sealed:
/// other crates can use it, but can't implement it, so new methods can be
/// added in a minor release.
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
    /// The carrier's name, as a checkout shows it.
    fn name(&self) -> &'static str;

    /// The carrier's rate card, lightest band first.
    fn bands(&self) -> &'static [Band];

    /// Whether the carrier gives each shipment a tracking number.
    fn tracked(&self) -> bool;

    /// Prices a shipment of `grams`, in pence.
    ///
    /// The price is the first band the weight fits in, plus 250p for
    /// [`Speed::NextDay`](crate::Speed::NextDay), plus 1p for each 100p of
    /// cover or part of it.
    ///
    /// # Errors
    ///
    /// Returns [`QuoteError::Unweighed`] for 0 g,
    /// [`QuoteError::TooHeavy`] for a weight over the heaviest band, and
    /// [`QuoteError::CoverTooHigh`] for cover over
    /// [`MAX_COVER_PENCE`](crate::MAX_COVER_PENCE), checked in that order.
    fn price_pence(&self, grams: u32, options: &QuoteOptions) -> Result<u32, QuoteError> {
        rates::price(self.bands(), grams, options)
    }
}

/// The postal service: cheap for small things, up to 20 kg, untracked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Post;

/// A courier: tracked, and takes up to 30 kg.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Courier;

impl Carrier for Post {
    fn name(&self) -> &'static str {
        "Post"
    }

    fn bands(&self) -> &'static [Band] {
        rates::post_bands()
    }

    fn tracked(&self) -> bool {
        false
    }
}

impl Carrier for Courier {
    fn name(&self) -> &'static str {
        "Courier"
    }

    fn bands(&self) -> &'static [Band] {
        rates::courier_bands()
    }

    fn tracked(&self) -> bool {
        true
    }
}
