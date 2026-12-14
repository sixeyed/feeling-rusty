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
/// cover, and change what you need. More options may be added in a minor
/// release, so a struct literal can't build one outside the crate.
///
/// ```
/// use l8_shipping_rates::{QuoteOptions, Speed};
///
/// let options = QuoteOptions::default()
///     .with_speed(Speed::NextDay)
///     .with_cover(2_500);
/// assert_eq!(options.speed, Speed::NextDay);
/// assert_eq!(options.cover_pence, 2_500);
/// ```
///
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
pub struct QuoteOptions {
    /// How quickly the shipment is delivered.
    pub speed: Speed,
    /// The value covered against loss, in pence. Each 100p of cover, or
    /// part of 100p, adds 1p to the price.
    pub cover_pence: u32,
}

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
