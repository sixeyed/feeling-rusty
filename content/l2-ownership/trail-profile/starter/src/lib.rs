//! Tools for a hiking trail's elevation profile.
//!
//! A profile is a list of elevation readings in metres, one every hundred
//! metres along the trail, in walking order. Whoever calls these functions
//! owns the readings. The functions hand back slices: borrowed views of part
//! of the caller's data, never copies of it.

/// The readings from position `start` up to, but not including, position
/// `end`. Positions past the end of the profile are pulled back to the end,
/// so this never panics.
pub fn section(profile: &[i32], start: usize, end: usize) -> &[i32] {
    todo!("borrow readings {start}..{end} out of {profile:?}")
}

/// The walk up: every reading from the start of the trail to the summit,
/// summit included. The summit is the first of the highest readings.
pub fn ascent(profile: &[i32]) -> &[i32] {
    todo!("borrow the readings up to and including the summit of {profile:?}")
}

/// The walk down: every reading from the summit to the end of the trail,
/// summit included.
pub fn descent(profile: &[i32]) -> &[i32] {
    todo!("borrow the readings from the summit of {profile:?} to the end")
}
