//! Trail log, part three: planning a walk.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch2;`.

/// Hours a walk takes: one hour for every 5 km, plus one hour for every
/// 600 m climbed. Each part is rounded down to whole hours.
pub fn hours_needed(km: u32, climb_m: u32) -> u32 {
    km / 5 + climb_m / 600;
}

/// The grade printed in the guide book: 'A' for less than 300 m of climbing,
/// 'B' for less than 800 m, and 'C' for anything more.
pub fn grade(climb_m: u32) -> char {
    let grade = if climb_m < 300 {
        'A'
    } else if climb_m < 800 {
        "B"
    } else {
        'C'
    };
    grade
}

/// Litres of water to carry: half a litre for each hour, and one extra litre
/// on a hot day.
pub fn water_litres(hours: u32, hot: bool) -> f64 {
    let base = hours as f64 * 0.5;
    let extra = if hot { 1.0 };
    base + extra
}

/// Snacks to pack for a group: each walker gets one snack bar for every two
/// hours (rounded down) and one piece of fruit.
pub fn snacks(walkers: u32, hours: u32) -> u32 {
    let per_walker = {
        let bars = hours / 2;
        let fruit = 1;
        bars + fruit;
    };
    walkers * per_walker
}
