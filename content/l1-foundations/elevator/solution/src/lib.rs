//! The brain of a lift controller.
//!
//! Floors are plain integers: `0` is the ground floor, negative numbers are
//! basements, and positive numbers are the floors above ground.

/// Which way the lift has to move to get from `current` to `target`:
/// `1` for up, `-1` for down, `0` if it is already there.
pub fn direction(current: i32, target: i32) -> i32 {
    if target > current {
        1
    } else if target < current {
        -1
    } else {
        0
    }
}

/// The text shown on the display for `floor`, in a building whose highest
/// floor is `top_floor`.
///
/// Ground is `G`, basements are `B1`, `B2`..., the top floor is `PH`, floors
/// above the top are `?`, and every other floor shows its number.
pub fn floor_label(floor: i32, top_floor: i32) -> String {
    match floor {
        0 => String::from("G"),
        ..=-1 => format!("B{}", -floor),
        n if n == top_floor => String::from("PH"),
        n if n > top_floor => String::from("?"),
        n => n.to_string(),
    }
}

/// How many seconds the lift takes to travel between two floors.
///
/// The first five floors of a trip take two seconds each; after that the lift
/// is at full speed and each floor takes one second.
pub fn travel_seconds(from: i32, to: i32) -> u32 {
    let floors = from.abs_diff(to);
    match floors {
        0..=5 => floors * 2,
        _ => 10 + (floors - 5),
    }
}

/// Every floor the lift arrives at on its way from `from` to `to`, in order.
/// The destination is included; the starting floor is not.
pub fn floors_passed(from: i32, to: i32) -> Vec<i32> {
    let mut floors = Vec::new();
    if from <= to {
        for floor in from + 1..=to {
            floors.push(floor);
        }
    } else {
        for floor in (to..from).rev() {
            floors.push(floor);
        }
    }
    floors
}

/// Lets passengers board in queue order until the next one would take the
/// lift over `capacity`. Returns how many boarded and their combined weight.
pub fn board(queue: &[u32], capacity: u32) -> (usize, u32) {
    let mut boarded = 0;
    let mut load = 0;
    while boarded < queue.len() && load + queue[boarded] <= capacity {
        load += queue[boarded];
        boarded += 1;
    }
    (boarded, load)
}

/// The first requested floor the lift reaches when it leaves `current` and
/// keeps moving in `direction` (`1` or `-1`).
///
/// `shaft` is `(bottom, top)`. If the lift would leave the shaft before
/// reaching a requested floor, the answer is `current`: it stays put.
pub fn next_stop(current: i32, direction: i32, requests: &[i32], shaft: (i32, i32)) -> i32 {
    let (bottom, top) = shaft;
    let mut floor = current;
    loop {
        floor += direction;
        if floor < bottom || floor > top {
            break current;
        }
        if requests.contains(&floor) {
            break floor;
        }
    }
}

/// Runs the lift up to the top of the shaft and then back down, stopping at
/// each requested floor on the way, and parks it the moment the last request
/// has been served.
///
/// Returns the floors in the order they were served, and how many floors the
/// lift travelled.
pub fn sweep(start: i32, requests: &[i32], shaft: (i32, i32)) -> (Vec<i32>, u32) {
    let (bottom, top) = shaft;
    let mut served = Vec::new();
    let mut travelled = 0;
    let mut floor = start;
    if requests.contains(&floor) {
        served.push(floor);
    }
    'run: for step in [1, -1] {
        let end = if step == 1 { top } else { bottom };
        while floor != end {
            if served.len() == requests.len() {
                break 'run;
            }
            floor += step;
            travelled += 1;
            if requests.contains(&floor) && !served.contains(&floor) {
                served.push(floor);
            }
        }
    }
    (served, travelled)
}
