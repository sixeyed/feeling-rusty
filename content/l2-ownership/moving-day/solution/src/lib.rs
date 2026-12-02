//! Moving day: the packing-list library of a small removals company.
//!
//! A packing list is a `Vec<String>` of item names. A box label is a
//! `String` like `Kitchen #3`. The van is a `Vec<String>` too.
//!
//! Functions that only read borrow what they are given, functions that
//! change something borrow it mutably, and a function takes ownership only
//! when it is going to keep the value.

// ---- Core: reading a packing list ----

/// How many items are on the list.
pub fn count_items(items: &[String]) -> usize {
    items.len()
}

/// True if an item called `name` is on the list.
pub fn has_item(items: &[String], name: &str) -> bool {
    for item in items {
        if item == name {
            return true;
        }
    }
    false
}

/// The label for a box: the room and the box number, like `Kitchen #3`.
pub fn box_label(room: &str, number: u32) -> String {
    format!("{room} #{number}")
}

/// One line for the paperwork, like `Kitchen #3 (2): kettle, mugs`.
/// A box with `glasses` in it gets ` - handle with care` on the end.
pub fn manifest(room: &str, number: u32, items: &[String]) -> String {
    let label = box_label(room, number);
    let count = count_items(items);
    let listing = items.join(", ");
    let mut line = format!("{label} ({count}): {listing}");
    if has_item(items, "glasses") {
        line.push_str(" - handle with care");
    }
    line
}

// ---- Stretch 1: loading the van ----

/// Loads an item at the back of the van. The van owns it from now on.
pub fn load(van: &mut Vec<String>, item: String) {
    van.push(item);
}

/// Takes the item at `position` off the van and hands it to the caller.
pub fn unload(van: &mut Vec<String>, position: usize) -> String {
    van.remove(position)
}

/// Moves everything from one van to the back of another, in the same order.
/// `from` is left empty.
pub fn transfer(from: &mut Vec<String>, to: &mut Vec<String>) {
    to.append(from);
}

// ---- Stretch 2: changing things ----

/// Marks a label as fragile: `Kitchen #3` becomes `Kitchen #3 [FRAGILE]`.
pub fn mark_fragile(label: &mut String) {
    label.push_str(" [FRAGILE]");
}

/// Takes every item called `name` off the list and returns how many there
/// were. The other items keep their order.
pub fn remove_item(items: &mut Vec<String>, name: &str) -> usize {
    let mut removed = 0;
    let mut i = 0;
    while i < items.len() {
        if items[i] == name {
            items.remove(i);
            removed += 1;
        } else {
            i += 1;
        }
    }
    removed
}

/// Writes the room after every item: `kettle` becomes `kettle (Kitchen)`.
pub fn tag_all(items: &mut [String], room: &str) {
    for item in items {
        item.push_str(" (");
        item.push_str(room);
        item.push(')');
    }
}

// ---- Stretch 3: weighing the boxes ----
// A packed box is a `(label, kilos)` pair. Every box weighs at least 1 kilo.

/// The combined weight of the boxes, in kilos.
pub fn total_weight(boxes: &[(String, u32)]) -> u32 {
    let mut total = 0;
    for packed in boxes {
        total += packed.1;
    }
    total
}

/// The label of the heaviest box, or the first of them if several weigh the
/// same. Empty if there are no boxes.
pub fn heaviest(boxes: &[(String, u32)]) -> &str {
    let mut label = "";
    let mut most = 0;
    for packed in boxes {
        if packed.1 > most {
            most = packed.1;
            label = &packed.0;
        }
    }
    label
}

/// True if one of the boxes has this label.
pub fn is_packed(boxes: &[(String, u32)], label: &str) -> bool {
    for packed in boxes {
        if packed.0 == label {
            return true;
        }
    }
    false
}

/// The driver's summary, like `3 boxes, 41 kg, heaviest: Loft #2`.
pub fn load_sheet(boxes: &[(String, u32)]) -> String {
    let count = boxes.len();
    let kilos = total_weight(boxes);
    let top = heaviest(boxes);
    format!("{count} boxes, {kilos} kg, heaviest: {top}")
}
