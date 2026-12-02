//! Moving day: the packing-list library of a small removals company.
//!
//! A packing list is a `Vec<String>` of item names. A box label is a
//! `String` like `Kitchen #3`. The van is a `Vec<String>` too.
//!
//! Everything in this file works, and all of it is wasteful: text and whole
//! lists are copied when nothing needed a copy. Refactor it one section at a
//! time, following the brief, without changing what any function does.

// ---- Core: reading a packing list ----

/// How many items are on the list.
pub fn count_items(items: Vec<String>) -> usize {
    items.len()
}

/// True if an item called `name` is on the list.
pub fn has_item(items: Vec<String>, name: String) -> bool {
    for item in items {
        if item == name {
            return true;
        }
    }
    false
}

/// The label for a box: the room and the box number, like `Kitchen #3`.
pub fn box_label(room: String, number: u32) -> String {
    format!("{room} #{number}")
}

/// One line for the paperwork, like `Kitchen #3 (2): kettle, mugs`.
/// A box with `glasses` in it gets ` - handle with care` on the end.
pub fn manifest(room: String, number: u32, items: Vec<String>) -> String {
    let label = box_label(room.clone(), number);
    let count = count_items(items.clone());
    let listing = items.join(", ");
    let mut line = format!("{label} ({count}): {listing}");
    if has_item(items.clone(), String::from("glasses")) {
        line.push_str(" - handle with care");
    }
    line
}

// ---- Stretch 1: loading the van ----

/// Loads an item at the back of the van. The van owns it from now on.
pub fn load(van: &mut Vec<String>, item: String) {
    van.push(item.clone());
}

/// Takes the item at `position` off the van and hands it to the caller.
pub fn unload(van: &mut Vec<String>, position: usize) -> String {
    let item = van[position].clone();
    van.remove(position);
    item
}

/// Moves everything from one van to the back of another, in the same order.
/// `from` is left empty.
pub fn transfer(from: &mut Vec<String>, to: &mut Vec<String>) {
    for item in from.iter() {
        to.push(item.clone());
    }
    from.clear();
}

// ---- Stretch 2: changing things ----

/// Marks a label as fragile: `Kitchen #3` becomes `Kitchen #3 [FRAGILE]`.
pub fn mark_fragile(label: String) -> String {
    format!("{label} [FRAGILE]")
}

/// Takes every item called `name` off the list.
pub fn remove_item(items: Vec<String>, name: String) -> Vec<String> {
    let mut kept = Vec::new();
    for item in items.iter() {
        if item.clone() != name.clone() {
            kept.push(item.clone());
        }
    }
    kept
}

/// Writes the room after every item: `kettle` becomes `kettle (Kitchen)`.
pub fn tag_all(items: Vec<String>, room: String) -> Vec<String> {
    let mut tagged = Vec::new();
    for item in items.iter() {
        tagged.push(format!("{item} ({room})"));
    }
    tagged
}

// ---- Stretch 3: weighing the boxes ----
// A packed box is a `(label, kilos)` pair. Every box weighs at least 1 kilo.

/// The combined weight of the boxes, in kilos.
pub fn total_weight(boxes: &Vec<(String, u32)>) -> u32 {
    let mut total = 0;
    for packed in boxes.iter() {
        total += packed.1.clone();
    }
    total
}

/// The label of the heaviest box, or the first of them if several weigh the
/// same. Empty if there are no boxes.
pub fn heaviest(boxes: &Vec<(String, u32)>) -> String {
    let mut label = String::new();
    let mut most = 0;
    for packed in boxes.iter() {
        if packed.1.clone() > most {
            most = packed.1.clone();
            label = packed.0.clone();
        }
    }
    label
}

/// True if one of the boxes has this label.
pub fn is_packed(boxes: &Vec<(String, u32)>, label: &String) -> bool {
    for packed in boxes.iter() {
        if packed.0.clone() == label.clone() {
            return true;
        }
    }
    false
}

/// The driver's summary, like `3 boxes, 41 kg, heaviest: Loft #2`.
pub fn load_sheet(boxes: &Vec<(String, u32)>) -> String {
    let count = boxes.len();
    let kilos = total_weight(&boxes);
    let top = heaviest(&boxes);
    format!(
        "{} boxes, {} kg, heaviest: {}",
        count,
        kilos,
        top.to_string()
    )
}
