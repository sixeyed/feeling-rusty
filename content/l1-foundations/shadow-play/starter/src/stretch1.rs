//! Trail log, part two: reading what walkers type in, and some sums.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch1;`.

/// How many letters have to be carved to put a trail name on a wooden sign.
/// Spaces at the start and end of the name don't count.
pub fn letters_to_carve(name: &str) -> usize {
    let mut name = name.trim();
    name = name.len();
    name
}

/// Reads a one-way distance typed in by a walker, such as " 12 ", and returns
/// the distance there and back. Anything that isn't a whole number counts
/// as zero, and a distance too big to double stops at `u32::MAX`.
pub fn round_trip_km(typed: &str) -> u32 {
    let one_way = typed.trim().parse().unwrap_or(0);
    one_way.saturating_mul(2)
}

/// Tidies up a distance typed in by a walker for the log book: " 7.50 "
/// becomes "7.5 km". Anything that isn't a number becomes "0 km".
pub fn tidy_distance(typed: &str) -> String {
    let km = typed.trim().parse().unwrap_or_default();
    format!("{km} km")
}

/// Average pace in minutes per kilometre, for example 90 minutes over
/// 7.5 km is 12.0.
pub fn pace(minutes: u32, km: f64) -> f64 {
    minutes / km
}

/// Total metres walked on a circuit: the number of laps times the length of
/// one lap. Keen walkers on long circuits can pass four billion metres, so
/// the answer is a `u64`.
pub fn total_metres(laps: u32, metres_per_lap: u32) -> u64 {
    let total: u64 = laps * metres_per_lap;
    total
}
