mod common;

use common::card_with;
use l8_loyalty_card::{Card, ParseCardError};

#[test]
#[should_panic(expected = "at most 9 stamps")]
fn a_card_cannot_start_fuller_than_full() {
    Card::with_stamps(10);
}

#[test]
fn a_card_reads_back_from_the_text_it_shows() -> Result<(), ParseCardError> {
    let card = card_with(7);
    let read_back: Card = card.to_string().parse()?;
    assert_eq!(read_back, card);
    Ok(())
}

#[test]
fn a_full_card_reads_back_full() -> Result<(), ParseCardError> {
    let card: Card = "9/9".parse()?;
    assert_eq!(card, card_with(9));
    Ok(())
}

#[test]
#[ignore = "the old till's cards, such as \"7 stamps\", can't be read yet"]
fn a_card_from_the_old_till_reads_back() -> Result<(), ParseCardError> {
    let card: Card = "7 stamps".parse()?;
    assert_eq!(card, card_with(7));
    Ok(())
}
