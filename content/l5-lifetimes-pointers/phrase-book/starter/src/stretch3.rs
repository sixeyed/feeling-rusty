//! Text the phrase book makes up, which isn't in any input.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch3;`.

/// A price as a French price tag shows it, with a decimal comma: 250 cents is
/// `"2,50 EUR"`.
pub fn price(cents: u32) -> &str {
    let tag = format!("{},{:02} EUR", cents / 100, cents % 100);
    &tag
}

/// A flashcard for one entry, in the phrase book's own line format:
/// `"thank you = merci"`.
pub fn flashcard<'a>(english: &'a str, french: &'a str) -> &'a str {
    let card = format!("{english} = {french}");
    &card
}
