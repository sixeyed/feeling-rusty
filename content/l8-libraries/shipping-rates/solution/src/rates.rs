//! The rate cards, kept as text in the form the carriers publish them: one
//! band a line, the heaviest weight in grams and then the price in pence.

use std::sync::OnceLock;

use crate::{Band, QuoteError, QuoteOptions, Speed, MAX_COVER_PENCE};

const POST_TABLE: &str = "
    100 85
    750 155
    2000 310
    10000 720
    20000 1150
";

const COURIER_TABLE: &str = "
    1000 450
    5000 620
    15000 890
    30000 1290
";

const NEXT_DAY_PENCE: u32 = 250;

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

fn read_table(table: &str) -> Vec<Band> {
    table
        .lines()
        .filter_map(|line| {
            let (grams, pence) = line.trim().split_once(' ')?;
            Some(Band {
                up_to_grams: grams.parse().expect("a weight in the table"),
                pence: pence.trim().parse().expect("a price in the table"),
            })
        })
        .collect()
}

pub(crate) fn price(bands: &[Band], grams: u32, options: &QuoteOptions) -> Result<u32, QuoteError> {
    if grams == 0 {
        return Err(QuoteError::Unweighed);
    }
    let band = bands
        .iter()
        .find(|band| grams <= band.up_to_grams)
        .ok_or(QuoteError::TooHeavy {
            grams,
            limit_grams: bands.last().map_or(0, |band| band.up_to_grams),
        })?;
    if options.cover_pence > MAX_COVER_PENCE {
        return Err(QuoteError::CoverTooHigh {
            pence: options.cover_pence,
            limit_pence: MAX_COVER_PENCE,
        });
    }
    let speed = match options.speed {
        Speed::Standard => 0,
        Speed::NextDay => NEXT_DAY_PENCE,
    };
    Ok(band.pence + speed + options.cover_pence.div_ceil(100))
}
