use l3_vending_machine::{parse_coin, parse_command, Coin, Command, ParseError};

#[test]
fn from_pence_finds_the_matching_coin() {
    assert_eq!(Coin::from_pence(5), Some(Coin::Five));
    assert_eq!(Coin::from_pence(100), Some(Coin::Pound));
    assert_eq!(Coin::from_pence(25), None);
}

#[test]
fn parse_coin_reads_a_value_in_pence() {
    assert_eq!(parse_coin("20"), Ok(Coin::Twenty));
    assert_eq!(parse_coin("50"), Ok(Coin::Fifty));
}

#[test]
fn parse_coin_explains_what_was_wrong() {
    assert_eq!(
        parse_coin("fifty"),
        Err(ParseError::NotANumber(String::from("fifty")))
    );
    assert_eq!(parse_coin("25"), Err(ParseError::NoSuchCoin(25)));
}

#[test]
fn parses_all_three_commands() {
    assert_eq!(parse_command("insert 50"), Ok(Command::Insert(Coin::Fifty)));
    assert_eq!(
        parse_command("select A1"),
        Ok(Command::Select(String::from("A1")))
    );
    assert_eq!(parse_command("refund"), Ok(Command::Refund));
}

#[test]
fn extra_spaces_around_words_are_ignored() {
    assert_eq!(
        parse_command("  insert   100 "),
        Ok(Command::Insert(Coin::Pound))
    );
}

#[test]
fn empty_input_and_unknown_commands_are_errors() {
    assert_eq!(parse_command(""), Err(ParseError::Empty));
    assert_eq!(parse_command("   "), Err(ParseError::Empty));
    assert_eq!(
        parse_command("shake"),
        Err(ParseError::UnknownCommand(String::from("shake")))
    );
}

#[test]
fn a_command_without_its_argument_is_an_error() {
    assert_eq!(parse_command("insert"), Err(ParseError::MissingArgument));
    assert_eq!(parse_command("select"), Err(ParseError::MissingArgument));
}

#[test]
fn a_bad_coin_error_passes_straight_through_parse_command() {
    assert_eq!(
        parse_command("insert lots"),
        Err(ParseError::NotANumber(String::from("lots")))
    );
    assert_eq!(parse_command("insert 3"), Err(ParseError::NoSuchCoin(3)));
}
