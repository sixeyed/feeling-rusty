//! The mail room of an office block.
//!
//! A parcel is represented by its label, a `String` such as `"Asha: boots"`:
//! who it is for, a colon, and what is inside. The shelf where parcels wait
//! to be collected is a `Vec<String>`, oldest parcel first.

/// Says whether a parcel with exactly this label is on the shelf.
/// Borrows the shelf: it only needs to look.
pub fn is_waiting(shelf: &[String], label: &str) -> bool {
    todo!("look along the {} parcels for {label:?}", shelf.len())
}

/// Puts a parcel at the end of the shelf and returns how many parcels are
/// now waiting. Borrows the shelf mutably, and takes ownership of the parcel.
pub fn check_in(shelf: &mut Vec<String>, parcel: String) -> usize {
    todo!("put {parcel:?} at the end of {shelf:?}")
}

/// Adds ` [FRAGILE]` to the end of a parcel's label, unless it is already
/// there. Takes ownership of the parcel and hands it back.
pub fn mark_fragile(parcel: String) -> String {
    todo!("add the marker to {parcel:?} and return it")
}
