use std::fmt;

/// Why a shipment can't be priced.
///
/// More reasons may be added in a minor release, so a `match` on this enum
/// outside the crate needs a `_` arm.
///
/// ```compile_fail
/// use l8_shipping_rates::QuoteError;
///
/// fn advice(error: &QuoteError) -> &'static str {
///     match error {
///         QuoteError::Unweighed => "weigh it first",
///         QuoteError::TooHeavy { .. } => "split it into two",
///         QuoteError::CoverTooHigh { .. } => "cover it yourself",
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuoteError {
    /// The shipment weighs 0 g, which means nobody weighed it.
    Unweighed,
    /// The shipment is heavier than the carrier's heaviest band.
    TooHeavy {
        /// What the shipment weighs.
        grams: u32,
        /// The most the carrier takes.
        limit_grams: u32,
    },
    /// The cover asked for is more than any quote includes.
    CoverTooHigh {
        /// The cover asked for.
        pence: u32,
        /// The most cover a quote includes, [`MAX_COVER_PENCE`](crate::MAX_COVER_PENCE).
        limit_pence: u32,
    },
}

impl fmt::Display for QuoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuoteError::Unweighed => write!(f, "the shipment hasn't been weighed"),
            QuoteError::TooHeavy { grams, limit_grams } => {
                write!(f, "{grams} g is over the limit of {limit_grams} g")
            }
            QuoteError::CoverTooHigh { pence, limit_pence } => {
                write!(f, "cover of {pence}p is over the limit of {limit_pence}p")
            }
        }
    }
}

impl std::error::Error for QuoteError {}
