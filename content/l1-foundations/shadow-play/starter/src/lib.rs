//! Trail log: small helpers for a hill-walking app.
//!
//! Every function in this file is finished, and the doc comment above each
//! one says what it is meant to do. None of it compiles yet. Read what the
//! compiler says about each error, fix it, and keep the behaviour the same.

/// Adds up the steps walked on each day of a week.
pub fn total_steps(week: [u32; 7]) -> u32 {
    let total = 0;
    for steps in week {
        total += steps;
    }
    total
}

/// The altitude in metres after starting at `start`, climbing `gain` metres
/// and then dropping `loss` metres.
pub fn altitude_after(start: u32, gain: u32, loss: u32) -> u32 {
    start += gain;
    start -= loss;
    start
}

/// Text for a trail sign: the name in capitals, a space, then the distance,
/// for example "TARN HOWS 3km".
pub fn trail_sign(name: &str, km: u32) -> String {
    let sign = name.to_uppercase();
    sign.push(' ');
    sign.push_str(&km.to_string());
    sign.push_str("km");
    sign
}

/// The numbers painted on the marker posts along a trail, counting down the
/// kilometres still to go. A 3 km trail has posts 3, 2, 1.
pub fn marker_posts(km: u32) -> Vec<u32> {
    let posts = Vec::new();
    let remaining = km;
    while remaining > 0 {
        posts.push(remaining);
        remaining -= 1;
    }
    posts
}

/// How many days of the week reached the step target.
pub fn days_on_target(week: [u32; 7], target: u32) -> u32 {
    let days = 0;
    for steps in week {
        if steps >= target {
            let days = days + 1;
        }
    }
    days
}
