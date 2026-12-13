mod common;

use std::fs;
use std::io;

use common::{card_with, TempDir};
use l8_loyalty_card::Card;

#[test]
fn a_saved_card_loads_back_the_same() -> io::Result<()> {
    let dir = TempDir::new();
    let file = dir.path().join("card.txt");
    card_with(3).save(&file)?;
    assert_eq!(Card::load(&file)?, card_with(3));
    Ok(())
}

#[test]
fn a_card_file_with_too_many_stamps_does_not_load() -> io::Result<()> {
    let dir = TempDir::new();
    let file = dir.path().join("card.txt");
    fs::write(&file, "12/9")?;
    let error = Card::load(&file).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    Ok(())
}
