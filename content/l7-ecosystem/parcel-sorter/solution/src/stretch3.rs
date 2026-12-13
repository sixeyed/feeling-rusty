//! Loading the vans. Each bay's parcels go out on a van of their own, in
//! the order they came off the belt, which is the order the driver
//! delivers them. A van has four shelves, A to D, and the round is shared
//! out over them in delivery order, so the driver works from shelf A to
//! shelf D.

use std::collections::BTreeMap;

/// The shelves in a van, in the order the driver works through them.
const SHELF_LABELS: [char; 4] = ['A', 'B', 'C', 'D'];
const SHELVES: usize = SHELF_LABELS.len();

/// A loaded van.
#[derive(Debug, Clone, PartialEq)]
pub struct Van {
    /// The bay its parcels came from.
    pub bay: String,
    /// The parcel ids on each shelf, in delivery order.
    pub shelves: BTreeMap<char, Vec<String>>,
    /// One line for each stop, in delivery order: `stop 1: P1001, shelf A`.
    pub manifest: Vec<String>,
}

/// One stop on a round.
#[derive(Debug, Clone, PartialEq)]
struct Stop {
    parcel: String,
    /// The stop's number on the round, as the driver counts: from 1.
    number: usize,
    /// The shelf the parcel goes on, counting from 0.
    shelf: usize,
}

/// One van for each bay, in bay order, loaded with that bay's parcels.
pub fn load_vans(bays: &BTreeMap<String, Vec<String>>) -> Vec<Van> {
    let mut vans = Vec::new();
    for (bay, parcels) in bays {
        let round = plan_round(parcels);
        vans.push(load_van(bay, &round));
    }
    vans
}

/// The stops on a round, in delivery order.
fn plan_round(parcels: &[String]) -> Vec<Stop> {
    parcels
        .iter()
        .enumerate()
        .map(|(index, parcel)| stop_for(parcel, index, parcels.len()))
        .collect()
}

/// The stop for the parcel at `index` (counting from 0) on a round of
/// `stops`, and its shelf: the round is shared out over the shelves in
/// order, a quarter to each.
fn stop_for(parcel: &str, index: usize, stops: usize) -> Stop {
    Stop {
        parcel: parcel.to_string(),
        number: index + 1,
        shelf: index * SHELVES / stops,
    }
}

/// Puts each stop's parcel on its shelf, and writes the manifest.
fn load_van(bay: &str, round: &[Stop]) -> Van {
    let mut van = Van {
        bay: bay.to_string(),
        shelves: BTreeMap::new(),
        manifest: Vec::new(),
    };
    for stop in round {
        van.shelves
            .entry(shelf_label(stop.shelf))
            .or_default()
            .push(stop.parcel.clone());
        van.manifest.push(manifest_line(stop));
    }
    van
}

/// The manifest's line for a stop.
fn manifest_line(stop: &Stop) -> String {
    format!(
        "stop {}: {}, shelf {}",
        stop.number,
        stop.parcel,
        shelf_label(stop.shelf)
    )
}

/// The label on a shelf, from its number (counting from 0). A number
/// with no shelf is a mistake in the caller, so the panic names the
/// caller's line.
#[track_caller]
fn shelf_label(shelf: usize) -> char {
    SHELF_LABELS[shelf]
}
