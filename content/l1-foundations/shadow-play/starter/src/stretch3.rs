//! Trail log, part four: looking back at a walk.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch3;`.

/// The hour on a 24-hour clock when a walk ends, given the hour it starts
/// and how many hours it takes (never more than 24). Starting at 22 and
/// walking for 5 hours ends at 3.
pub fn finish_hour(start_hour: u32, hours: u32) -> u32 {
    if start_hour + hours >= 24 {
        let finish = start_hour + hours - 24;
    } else {
        let finish = start_hour + hours;
    }
    finish
}

/// A label for the booking sheet: the head count, then "solo" for one
/// walker, "small group" for up to six, and "large group" for more.
/// For example "4 (small group)".
pub fn party_label(walkers: u32) -> String {
    let size;
    if walkers == 1 {
        size = "solo";
    } else if walkers <= 6 {
        size = "small group";
    }
    format!("{walkers} ({size})")
}

/// The highest of a week of daily altitude readings, in metres.
pub fn highest_point(readings: [u32; 7]) -> u32 {
    let highest: u32;
    for reading in readings {
        if reading > highest {
            highest = reading;
        }
    }
    highest
}

/// Total metres climbed over a week of altitude readings: the sum of every
/// rise from one reading to the next. Drops don't count, and neither does
/// the height of the first reading.
pub fn total_climb(readings: [u32; 7]) -> u32 {
    let climb: u32;
    let previous;
    for reading in readings {
        if reading > previous {
            climb += reading - previous;
        }
        previous = reading;
    }
    climb
}
