//! Delivery prices for online shops.
//!
//! Each carrier has a rate card of weight bands. A quote is the price of the
//! band a shipment's weight falls in, plus anything its [`QuoteOptions`] add:
//! next-day delivery, and cover against loss.
//!
//! ```
//! use l8_shipping_rates::{Carrier, Courier, QuoteOptions, Speed};
//!
//! let options = QuoteOptions::default().with_speed(Speed::NextDay);
//! assert_eq!(Courier.price_pence(3_000, &options)?, 870);
//! # Ok::<(), l8_shipping_rates::QuoteError>(())
//! ```

mod carrier;
mod error;
mod options;
mod rates;

pub use carrier::{Band, Carrier, Courier, Post};
pub use error::QuoteError;
pub use options::{QuoteOptions, Speed, MAX_COVER_PENCE};

/// Prices a shipment of `grams` sent by [`Post`], in pence.
///
/// This was the whole library before there was more than one carrier, and
/// it gives the same answer as [`Post`]'s [`Carrier::price_pence`].
///
/// # Errors
///
/// Returns the same errors as [`Carrier::price_pence`].
#[deprecated(
    since = "2.0.0",
    note = "use `Post.price_pence(grams, options)`, with the `Carrier` trait in scope"
)]
pub fn quote_pence(grams: u32, options: &QuoteOptions) -> Result<u32, QuoteError> {
    Post.price_pence(grams, options)
}
