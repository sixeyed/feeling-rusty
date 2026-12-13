//! The loyalty card for Pressed, the juice bar on Wharf Lane: a stamp for
//! every drink paid for, and a free drink once the card is full.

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

    /// How many stamps are on the card.
    pub fn stamps(&self) -> u32 {
        self.stamps
    }

    /// Records one drink bought with this card, and says whether the
    /// customer pays for it.
    pub fn buy(&mut self) -> Price {
        // The rule isn't written yet: every drink is paid for, and no stamp
        // goes on the card.
        Price::Paid
    }
}
