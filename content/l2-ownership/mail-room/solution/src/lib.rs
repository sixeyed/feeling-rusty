//! The mail room of an office block.
//!
//! A parcel is represented by its label, a `String` such as `"Asha: boots"`:
//! who it is for, a colon, and what is inside. The shelf where parcels wait
//! to be collected is a `Vec<String>`, oldest parcel first.

/// The marker added to the label of a parcel that needs careful handling.
const FRAGILE: &str = " [FRAGILE]";

/// Says whether a parcel with exactly this label is on the shelf.
/// Borrows the shelf: it only needs to look.
pub fn is_waiting(shelf: &[String], label: &str) -> bool {
    for parcel in shelf {
        if parcel == label {
            return true;
        }
    }
    false
}

/// Puts a parcel at the end of the shelf and returns how many parcels are
/// now waiting. Borrows the shelf mutably, and takes ownership of the parcel.
pub fn check_in(shelf: &mut Vec<String>, parcel: String) -> usize {
    shelf.push(parcel);
    shelf.len()
}

/// Adds ` [FRAGILE]` to the end of a parcel's label, unless it is already
/// there. Takes ownership of the parcel and hands it back.
pub fn mark_fragile(mut parcel: String) -> String {
    if !parcel.ends_with(FRAGILE) {
        parcel.push_str(FRAGILE);
    }
    parcel
}

/// Counts the parcels on the shelf whose label starts with `name`.
pub fn count_for(shelf: &[String], name: &str) -> usize {
    let mut count = 0;
    for parcel in shelf {
        if parcel.starts_with(name) {
            count += 1;
        }
    }
    count
}

/// Replaces the first parcel labelled `old` with the label `new`, in the
/// same place on the shelf. Returns `false` if no parcel has the old label.
pub fn relabel(shelf: &mut [String], old: &str, new: String) -> bool {
    for parcel in shelf.iter_mut() {
        if *parcel == old {
            *parcel = new;
            return true;
        }
    }
    false
}

/// Sends the van out. The van and everything in it are gone afterwards;
/// what comes back is the manifest, such as `Dispatched 2 [a] [b]`.
pub fn dispatch(van: Vec<String>) -> String {
    let mut manifest = format!("Dispatched {}", van.len());
    for parcel in van {
        manifest.push_str(" [");
        manifest.push_str(&parcel);
        manifest.push(']');
    }
    manifest
}

/// Moves every parcel from the van to the end of the shelf, keeping their
/// order, and returns how many were moved. The van is left empty.
pub fn unload(van: &mut Vec<String>, shelf: &mut Vec<String>) -> usize {
    let moved = van.len();
    shelf.append(van);
    moved
}

/// Takes every parcel whose label starts with `name` off the shelf and hands
/// them to the caller, in shelf order. The other parcels keep their order.
pub fn collect_for(shelf: &mut Vec<String>, name: &str) -> Vec<String> {
    let mut collected = Vec::new();
    let mut position = 0;
    while position < shelf.len() {
        if shelf[position].starts_with(name) {
            collected.push(shelf.remove(position));
        } else {
            position += 1;
        }
    }
    collected
}

/// The recipient's name: the part of the label before the first colon, or
/// the whole label if it has no colon. Borrowed from the label.
pub fn recipient(label: &str) -> &str {
    match label.find(':') {
        Some(colon) => &label[..colon],
        None => label,
    }
}

/// The label of the parcel that has waited longest (the first on the shelf),
/// borrowed from the shelf, or `""` if the shelf is empty.
pub fn oldest(shelf: &[String]) -> &str {
    match shelf.first() {
        Some(label) => label,
        None => "",
    }
}

/// The parcels that don't fit on a shelf with room for `capacity`: everything
/// after the first `capacity` parcels, borrowed from the shelf.
pub fn overflow(shelf: &[String], capacity: usize) -> &[String] {
    if shelf.len() > capacity {
        &shelf[capacity..]
    } else {
        &[]
    }
}
