//! Parking meter: turns coins into parking time.
//!
//! All money is in whole pence and all time is in whole minutes.

const MINUTES_PER_HOUR: u32 = 60;

/// The fine for each minute a car stays past its paid time, in pence.
const FINE_PENCE_PER_MINUTE: u32 = 20;

/// Adds up a handful of coins. Each coin is its value in pence.
pub fn coin_total(coins: &[u8]) -> u32 {
    let mut total = 0;
    for coin in coins {
        total += u32::from(*coin);
    }
    total
}

/// How many whole minutes `pence` buys when an hour costs `pence_per_hour`.
///
/// Part minutes are rounded down. Panics if `pence_per_hour` is zero, and
/// overflows for very large amounts; see [`checked_minutes`] for a version
/// that does neither.
pub fn minutes_bought(pence: u32, pence_per_hour: u32) -> u32 {
    pence * MINUTES_PER_HOUR / pence_per_hour
}

/// Splits a number of minutes into (hours, leftover minutes) for the display.
pub fn hours_and_minutes(minutes: u32) -> (u32, u32) {
    (minutes / MINUTES_PER_HOUR, minutes % MINUTES_PER_HOUR)
}

/// Like [`minutes_bought`], but returns `None` instead of going wrong.
///
/// `None` means the rate was zero, or `pence * 60` does not fit in a `u32`.
pub fn checked_minutes(pence: u32, pence_per_hour: u32) -> Option<u32> {
    match pence.checked_mul(MINUTES_PER_HOUR) {
        Some(pence_minutes) => pence_minutes.checked_div(pence_per_hour),
        None => None,
    }
}

/// Adds newly bought minutes to the time remaining on the 16-bit display.
///
/// The display cannot show more than `u16::MAX` minutes, so the result stops
/// there rather than wrapping round.
pub fn top_up(remaining: u16, bought: u32) -> u16 {
    let bought = u16::try_from(bought).unwrap_or(u16::MAX);
    remaining.saturating_add(bought)
}

/// Minutes left on the meter: positive while time remains, negative once the
/// car has overstayed.
pub fn balance(paid_minutes: u16, elapsed_minutes: u16) -> i32 {
    i32::from(paid_minutes) - i32::from(elapsed_minutes)
}

/// The fine in pence for a balance from [`balance`]: nothing while time
/// remains, then 20p a minute, capped at `u32::MAX`.
pub fn fine_pence(balance: i32) -> u32 {
    if balance >= 0 {
        0
    } else {
        balance.unsigned_abs().saturating_mul(FINE_PENCE_PER_MINUTE)
    }
}
