use l5_phrase_book::{entry_for, first_word, parse_entry, translate};

fn entries() -> Vec<(String, String)> {
    let mut entries = Vec::new();
    for line in [
        "hello = bonjour",
        "thank you = merci",
        "please = s'il vous plaît",
        "station = gare",
        "where is = où est",
    ] {
        let (english, french) = parse_entry(line);
        entries.push((english.to_string(), french.to_string()));
    }
    entries
}

#[test]
fn an_entry_splits_into_its_two_halves() {
    assert_eq!(parse_entry("thank you = merci"), ("thank you", "merci"));
    assert_eq!(parse_entry("  station=gare "), ("station", "gare"));
    assert_eq!(parse_entry("goodbye"), ("goodbye", ""));
}

#[test]
fn first_word_borrows_from_the_phrase() {
    let phrase = String::from("  où est la gare");
    let word = first_word(&phrase);
    assert_eq!(word, "où");
    assert_eq!(word.as_ptr(), phrase[2..].as_ptr());
    assert_eq!(first_word("   "), "");
}

#[test]
fn translate_finds_the_french_for_an_english_phrase() {
    let entries = entries();
    assert_eq!(translate(&entries, "thank you"), Some("merci"));
    assert_eq!(translate(&entries, "where is"), Some("où est"));
    assert_eq!(translate(&entries, "merci"), None);
    assert_eq!(translate(&entries, "goodbye"), None);
}

#[test]
fn a_translation_is_borrowed_from_the_entries() {
    let entries = entries();
    let french: Option<&str> = translate(&entries, "station");
    assert_eq!(french.map(str::as_ptr), Some(entries[3].1.as_ptr()));
}

#[test]
fn a_translation_outlives_the_word_you_looked_up() {
    let entries = entries();
    let french = {
        let typed = String::from("please");
        translate(&entries, &typed)
    };
    assert_eq!(french, Some("s'il vous plaît"));
}

#[test]
fn an_entry_is_found_by_either_language() {
    let entries = entries();
    let found: Option<&(String, String)> = entry_for(&entries, "gare");
    assert!(std::ptr::eq(found.unwrap(), &entries[3]));
    assert_eq!(entry_for(&entries, "hello"), Some(&entries[0]));
    assert_eq!(entry_for(&entries, "au revoir"), None);
}

#[test]
fn an_entry_outlives_the_word_you_looked_up() {
    let entries = entries();
    let entry = {
        let typed = String::from("merci");
        entry_for(&entries, &typed)
    };
    assert_eq!(entry, Some(&entries[1]));
}
