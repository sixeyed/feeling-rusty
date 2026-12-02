//! Parking meter: turns coins into parking time.
//!
//! All money is in whole pence and all time is in whole minutes.

/// Adds up a handful of coins. Each coin is its value in pence.
pub fn coin_total(coins: &[u8]) -> u32 {
    todo!("add up the coins in {coins:?}")
}

/// How many whole minutes `pence` buys when an hour costs `pence_per_hour`.
pub fn minutes_bought(pence: u32, pence_per_hour: u32) -> u32 {
    todo!("work out the minutes {pence}p buys at {pence_per_hour}p an hour")
}

/// Splits a number of minutes into (hours, leftover minutes) for the display.
pub fn hours_and_minutes(minutes: u32) -> (u32, u32) {
    todo!("split {minutes} minutes into hours and minutes")
}
