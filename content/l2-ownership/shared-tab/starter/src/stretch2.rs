//! Paying. The tab is a list of `(name, pence owed)` pairs.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

/// Where `name` is on the tab, counting from zero, if they are on it.
fn position(tab: &[(String, u32)], name: &str) -> Option<usize> {
    let mut i = 0;
    while i < tab.len() {
        if tab[i].0 == name {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// `name` hands over `amount` pence. It comes off what they owe, which never
/// goes below zero. Returns their change: whatever they handed over beyond
/// what they owed. Someone who isn't on the tab gets all of it back.
pub fn pay(tab: &mut [(String, u32)], name: &str, amount: u32) -> u32 {
    match position(tab, name) {
        Some(i) => {
            let mut entry = tab[i].clone();
            let paid = if amount > entry.1 { entry.1 } else { amount };
            entry.1 -= paid;
            amount - paid
        }
        None => amount,
    }
}

/// "I'll get yours." Everything `friend` owes moves onto `payer`, leaving
/// `friend` owing nothing, and the result is true. If either of them isn't
/// on the tab the result is false and nothing changes. Covering yourself
/// changes nothing.
pub fn cover(tab: &mut [(String, u32)], payer: &str, friend: &str) -> bool {
    let p = match position(tab, payer) {
        Some(i) => i,
        None => return false,
    };
    let f = match position(tab, friend) {
        Some(i) => i,
        None => return false,
    };
    let mut paying = tab[p].clone();
    let mut covered = tab[f].clone();
    paying.1 += covered.1;
    covered.1 = 0;
    true
}
