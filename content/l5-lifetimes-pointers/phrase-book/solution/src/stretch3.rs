//! Text the phrase book makes up, which isn't in any input.

/// A price as a French price tag shows it, with a decimal comma: 250 cents is
/// `"2,50 EUR"`.
pub fn price(cents: u32) -> String {
    format!("{},{:02} EUR", cents / 100, cents % 100)
}

/// A flashcard for one entry, in the phrase book's own line format:
/// `"thank you = merci"`.
pub fn flashcard(english: &str, french: &str) -> String {
    format!("{english} = {french}")
}
