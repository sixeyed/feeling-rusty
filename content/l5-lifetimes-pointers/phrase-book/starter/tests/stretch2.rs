use l5_phrase_book::stretch2::PhraseBook;

fn book() -> PhraseBook {
    let mut book = PhraseBook::new();
    book.add("where", "où");
    book.add("is", "est");
    book.add("the", "la");
    book.add("station", "gare");
    book
}

#[test]
fn lookup_finds_the_french_for_a_word() {
    let book = book();
    assert_eq!(book.lookup("station"), Some("gare"));
    assert_eq!(book.lookup("gare"), None);
    assert_eq!(PhraseBook::new().lookup("station"), None);
}

#[test]
fn a_looked_up_word_outlives_the_word_you_typed() {
    let book = book();
    let french = {
        let typed = String::from("where");
        book.lookup(&typed)
    };
    assert_eq!(french, Some("où"));
}

#[test]
fn first_unknown_is_the_first_word_the_book_has_no_entry_for() {
    let book = book();
    assert_eq!(
        book.first_unknown("where is the museum and the beach"),
        Some("museum")
    );
    assert_eq!(book.first_unknown("where is the station"), None);
    assert_eq!(book.first_unknown(""), None);
}

#[test]
fn an_unknown_word_is_borrowed_from_the_sentence() {
    let book = book();
    let sentence = String::from("where is the bakery");
    let unknown = book.first_unknown(&sentence);
    assert_eq!(unknown.map(str::as_ptr), Some(sentence[13..].as_ptr()));
}

#[test]
fn an_unknown_word_can_be_added_to_the_book() {
    let mut book = book();
    let sentence = String::from("where is the museum");
    if let Some(word) = book.first_unknown(&sentence) {
        book.add(word, "musée");
    }
    assert_eq!(book.lookup("museum"), Some("musée"));
    assert_eq!(book.first_unknown(&sentence), None);
}

#[test]
fn an_unknown_word_outlives_the_book() {
    let sentence = String::from("where is the beach");
    let unknown = {
        let book = book();
        book.first_unknown(&sentence)
    };
    assert_eq!(unknown, Some("beach"));
}
