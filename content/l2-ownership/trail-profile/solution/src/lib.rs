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
    let end = end.min(profile.len());
    let start = start.min(end);
    &profile[start..end]
}

/// The position of the summit: the first of the highest readings, or 0 for
/// an empty profile.
fn summit_position(profile: &[i32]) -> usize {
    let mut summit = 0;
    for position in 1..profile.len() {
        if profile[position] > profile[summit] {
            summit = position;
        }
    }
    summit
}

/// The walk up: every reading from the start of the trail to the summit,
/// summit included. The summit is the first of the highest readings.
pub fn ascent(profile: &[i32]) -> &[i32] {
    if profile.is_empty() {
        return profile;
    }
    &profile[..=summit_position(profile)]
}

/// The walk down: every reading from the summit to the end of the trail,
/// summit included.
pub fn descent(profile: &[i32]) -> &[i32] {
    &profile[summit_position(profile)..]
}

/// Every climb on the trail, in walking order. A climb is a run of two or
/// more readings, each higher than the one before it.
pub fn climbs(profile: &[i32]) -> Vec<&[i32]> {
    let mut found = Vec::new();
    let mut start = 0;
    for end in 1..=profile.len() {
        if end == profile.len() || profile[end] <= profile[end - 1] {
            if end - start >= 2 {
                found.push(&profile[start..end]);
            }
            start = end;
        }
    }
    found
}

/// The climb with the most readings, or the earliest of them if several are
/// equally long. Empty if the trail never climbs.
pub fn longest_climb(profile: &[i32]) -> &[i32] {
    let mut longest = &profile[..0];
    for climb in climbs(profile) {
        if climb.len() > longest.len() {
            longest = climb;
        }
    }
    longest
}

/// Writes the readings in `from` into `to` in reverse order: the first
/// reading of `from` lands in the last place of `to`.
///
/// Panics if `to` is shorter than `from`.
pub fn copy_reversed(from: &[i32], to: &mut [i32]) {
    for position in 0..from.len() {
        to[to.len() - 1 - position] = from[position];
    }
}

/// Makes the second half of a section the mirror image of its first half,
/// in place. The middle reading of an odd-length section is left alone.
pub fn mirror(profile: &mut [i32]) {
    let half = profile.len() / 2;
    let (out, back) = profile.split_at_mut(profile.len() - half);
    copy_reversed(&out[..half], back);
}

/// Turns a one-way trail into an out-and-back: appends the readings again in
/// reverse order, without repeating the turnaround point.
pub fn add_return_leg(profile: &mut Vec<i32>) {
    let mut position = profile.len().saturating_sub(1);
    while position > 0 {
        position -= 1;
        let reading = profile[position];
        profile.push(reading);
    }
}

/// Splits a comma-separated line of waypoint names at its first comma: the
/// first name, and everything after the comma. With no comma, the whole line
/// is the name and the rest is empty.
pub fn first_waypoint(line: &str) -> (&str, &str) {
    match line.find(',') {
        Some(comma) => (&line[..comma], &line[comma + 1..]),
        None => (line, &line[line.len()..]),
    }
}

/// The name at position `n` in a comma-separated line, counting from 0.
/// Empty if the line has fewer names than that.
pub fn waypoint(line: &str, n: usize) -> &str {
    let mut rest = line;
    for _ in 0..n {
        match rest.find(',') {
            Some(comma) => rest = &rest[comma + 1..],
            None => return "",
        }
    }
    let (name, _) = first_waypoint(rest);
    name
}

/// The first `max_chars` characters of a name, or all of it if it is no
/// longer than that. Counts characters, not bytes.
pub fn short_name(name: &str, max_chars: usize) -> &str {
    match name.char_indices().nth(max_chars) {
        Some((offset, _)) => &name[..offset],
        None => name,
    }
}
