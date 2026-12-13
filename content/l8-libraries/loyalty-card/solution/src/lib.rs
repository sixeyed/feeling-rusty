//! The loyalty card for Pressed, the juice bar on Wharf Lane: a stamp for
//! every drink paid for, and a free drink once the card is full.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::str::FromStr;

/// How many stamps fill a card.
pub const STAMPS_TO_FILL: u32 = 9;

/// What the customer pays for one drink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Price {
    /// The customer pays the usual price.
    Paid,
    /// The drink is on the house.
    Free,
}

/// One customer's loyalty card.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Card {
    stamps: u32,
}

impl Card {
    /// A new card, with no stamps on it.
    pub fn new() -> Card {
        Card::default()
    }

    /// A card that already has `stamps` stamps on it.
    ///
    /// # Panics
    ///
    /// If `stamps` is more than a card holds.
    pub fn with_stamps(stamps: u32) -> Card {
        assert!(
            stamps <= STAMPS_TO_FILL,
            "a card holds at most {STAMPS_TO_FILL} stamps, not {stamps}"
        );
        Card { stamps }
    }

    /// How many stamps are on the card.
    pub fn stamps(&self) -> u32 {
        self.stamps
    }

    /// Records one drink bought with this card, and says whether the
    /// customer pays for it.
    pub fn buy(&mut self) -> Price {
        if self.stamps == STAMPS_TO_FILL {
            self.stamps = 0;
            Price::Free
        } else {
            self.stamps += 1;
            Price::Paid
        }
    }

    /// Records a round of `drinks` drinks bought together with this card,
    /// and says how many of them are free.
    pub fn buy_round(&mut self, drinks: u32) -> u32 {
        let (free, stamps) = free_drinks_in(self.stamps, drinks);
        self.stamps = stamps;
        free
    }

    /// Writes the card to `path`, as its text.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::write(path, self.to_string())
    }

    /// Reads a card that [`Card::save`] wrote.
    pub fn load(path: &Path) -> io::Result<Card> {
        let text = fs::read_to_string(path)?;
        text.trim()
            .parse()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }
}

/// For a round of `drinks` on a card with `stamps` stamps: how many of the
/// drinks are free, and how many stamps the card has afterwards.
///
/// Every tenth drink counting from an empty card is free, so this works on
/// the remainder of the round after its whole cards, which keeps the sum
/// small enough for a `u32` however big the round is.
fn free_drinks_in(stamps: u32, drinks: u32) -> (u32, u32) {
    let per_card = STAMPS_TO_FILL + 1;
    let past_last_card = stamps + drinks % per_card;
    (
        drinks / per_card + past_last_card / per_card,
        past_last_card % per_card,
    )
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{STAMPS_TO_FILL}", self.stamps)
    }
}

/// Why some text isn't a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseCardError {
    /// The text isn't a number of stamps followed by `/9`.
    NotACard,
    /// The text has more stamps than a card holds.
    TooManyStamps(u32),
}

impl fmt::Display for ParseCardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseCardError::NotACard => write!(f, "expected stamps out of 9, such as 4/9"),
            ParseCardError::TooManyStamps(stamps) => write!(
                f,
                "a card holds at most {STAMPS_TO_FILL} stamps, not {stamps}"
            ),
        }
    }
}

impl std::error::Error for ParseCardError {}

impl FromStr for Card {
    type Err = ParseCardError;

    /// Reads a card from its text, such as `4/9`.
    fn from_str(text: &str) -> Result<Card, ParseCardError> {
        let stamps: u32 = text
            .strip_suffix("/9")
            .and_then(|stamps| stamps.parse().ok())
            .ok_or(ParseCardError::NotACard)?;
        if stamps > STAMPS_TO_FILL {
            return Err(ParseCardError::TooManyStamps(stamps));
        }
        Ok(Card { stamps })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_with_no_drinks_frees_nothing() {
        assert_eq!(free_drinks_in(4, 0), (0, 4));
    }

    #[test]
    fn the_drink_after_a_full_card_is_free() {
        assert_eq!(free_drinks_in(9, 1), (1, 0));
    }

    #[test]
    fn a_round_that_just_fills_the_card_is_all_paid() {
        assert_eq!(free_drinks_in(0, 9), (0, 9));
    }

    #[test]
    fn a_round_of_whole_cards_leaves_the_stamps_as_they_were() {
        assert_eq!(free_drinks_in(3, 20), (2, 3));
    }

    #[test]
    fn the_biggest_round_does_not_overflow() {
        assert_eq!(free_drinks_in(9, u32::MAX), (429_496_730, 4));
    }
}
