//! Ordering. The tab is a list of `(name, pence owed)` pairs.

/// Puts an order costing `price` pence on `name`'s part of the tab. Someone
/// who isn't on the tab yet joins at the end, owing `price`.
pub fn add_order(tab: &mut Vec<(String, u32)>, name: &str, price: u32) {
    for entry in tab.iter_mut() {
        if entry.0 == name {
            entry.1 += price;
            return;
        }
    }
    tab.push((name.to_string(), price));
}

/// Splits a round costing `price` pence evenly between everyone on the tab.
/// When it doesn't divide exactly, the spare pence go one each to the people
/// nearest the front of the tab, so the amounts added always come to `price`.
/// An empty tab is left alone.
pub fn split_round(tab: &mut [(String, u32)], price: u32) {
    if tab.is_empty() {
        return;
    }
    let people = tab.len() as u32;
    let share = price / people;
    let mut spare = price % people;
    for entry in tab.iter_mut() {
        entry.1 += share;
        if spare > 0 {
            entry.1 += 1;
            spare -= 1;
        }
    }
}
