//! The brain of a lift controller.
//!
//! Floors are plain integers: `0` is the ground floor, negative numbers are
//! basements, and positive numbers are the floors above ground.

/// Which way the lift has to move to get from `current` to `target`:
/// `1` for up, `-1` for down, `0` if it is already there.
pub fn direction(current: i32, target: i32) -> i32 {
    todo!()
}

/// The text shown on the display for `floor`, in a building whose highest
/// floor is `top_floor`.
pub fn floor_label(floor: i32, top_floor: i32) -> String {
    todo!()
}

/// How many seconds the lift takes to travel between two floors.
pub fn travel_seconds(from: i32, to: i32) -> u32 {
    todo!()
}
