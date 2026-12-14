use l8_loyalty_card::{Card, ParseCardError};

#[test]
fn with_stamps_puts_that_many_stamps_on_the_card() {
    assert_eq!(Card::with_stamps(0).stamps(), 0);
    assert_eq!(Card::with_stamps(9).stamps(), 9);
}

#[test]
#[should_panic(expected = "a card holds at most 9 stamps, not 10")]
fn with_stamps_refuses_more_than_a_card_holds() {
    Card::with_stamps(10);
}

#[test]
fn a_card_shows_its_stamps_out_of_nine() {
    assert_eq!(Card::new().to_string(), "0/9");
    assert_eq!(Card::with_stamps(4).to_string(), "4/9");
}

#[test]
fn a_card_reads_back_from_its_text() -> Result<(), ParseCardError> {
    let card: Card = "7/9".parse()?;
    assert_eq!(card, Card::with_stamps(7));
    Ok(())
}

#[test]
fn more_stamps_than_a_card_holds_is_an_error() {
    assert_eq!(
        "12/9".parse::<Card>(),
        Err(ParseCardError::TooManyStamps(12))
    );
}

#[test]
fn text_that_is_not_a_card_is_an_error() {
    for text in ["", "7", "seven/9", "7/10", "-1/9", "7/9 stamps"] {
        assert_eq!(
            text.parse::<Card>(),
            Err(ParseCardError::NotACard),
            "{text:?}"
        );
    }
}

#[test]
fn parse_errors_say_what_was_wrong() {
    assert_eq!(
        ParseCardError::NotACard.to_string(),
        "expected stamps out of 9, such as 4/9"
    );
    assert_eq!(
        ParseCardError::TooManyStamps(12).to_string(),
        "a card holds at most 9 stamps, not 12"
    );
}
