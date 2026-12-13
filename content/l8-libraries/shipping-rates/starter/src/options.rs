/// The most cover against loss that a quote can include, in pence: £500.
pub const MAX_COVER_PENCE: u32 = 50_000;

/// How quickly the shipment is delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Speed {
    /// Two to three working days, at the band's price.
    #[default]
    Standard,
    /// The next working day, for 250p more.
    NextDay,
}

/// What a shop asks for on top of the carrier's price for the weight.
///
/// Start from [`QuoteOptions::default`], which is standard delivery with no
/// cover, and change what you need.
///
/// ```
/// use l8_shipping_rates::{QuoteOptions, Speed};
///
/// let mut options = QuoteOptions::default();
/// options.speed = Speed::NextDay;
/// assert_eq!(options.cover_pence, 0);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QuoteOptions {
    /// How quickly the shipment is delivered.
    pub speed: Speed,
    /// The value covered against loss, in pence. Each 100p of cover, or
    /// part of 100p, adds 1p to the price.
    pub cover_pence: u32,
}
