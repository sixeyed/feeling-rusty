// Your helpers, from tests/common/mod.rs.
mod common;

use std::fs;
use std::io;

use common::{card_with, TempDir};
use l8_loyalty_card::Card;

#[test]
fn card_with_gives_a_card_with_that_many_stamps() {
    assert_eq!(card_with(0).stamps(), 0);
    assert_eq!(card_with(6).stamps(), 6);
    assert_eq!(card_with(9).stamps(), 9);
}

#[test]
fn a_temp_dir_is_a_new_empty_directory_in_the_system_temp_dir() {
    let dir = TempDir::new();
    assert!(dir.path().starts_with(std::env::temp_dir()));
    assert!(dir.path().is_dir());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn two_temp_dirs_are_different_directories() {
    let first = TempDir::new();
    let second = TempDir::new();
    assert_ne!(first.path(), second.path());
}

#[test]
fn a_temp_dir_and_everything_in_it_go_when_it_is_dropped() {
    let dir = TempDir::new();
    let path = dir.path().to_path_buf();
    fs::write(path.join("card.txt"), "3/9").unwrap();
    drop(dir);
    assert!(!path.exists(), "{} is still there", path.display());
}

#[test]
fn a_saved_card_loads_back_with_its_stamps() {
    let dir = TempDir::new();
    let file = dir.path().join("card.txt");
    card_with(6).save(&file).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap().trim(), "6/9");
    assert_eq!(Card::load(&file).unwrap(), card_with(6));
}

#[test]
fn load_ignores_whitespace_around_the_text() {
    let dir = TempDir::new();
    let file = dir.path().join("card.txt");
    fs::write(&file, "4/9\n").unwrap();
    assert_eq!(Card::load(&file).unwrap().stamps(), 4);
}

#[test]
fn loading_a_file_that_is_not_a_card_is_an_invalid_data_error() {
    let dir = TempDir::new();
    let file = dir.path().join("card.txt");
    fs::write(&file, "one free smoothie").unwrap();
    let error = Card::load(&file).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}
