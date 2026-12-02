use l1_char_census::{char_count, letter_count, widest_line, word_count};

#[test]
fn counts_characters_not_bytes() {
    assert_eq!(char_count("plain text"), 10);
    assert_eq!(char_count("naïve café"), 10, "naïve café");
    assert_eq!(char_count("🦀🦀🦀"), 3, "three crab emoji");
    assert_eq!(char_count(""), 0);
}

#[test]
fn accented_letters_count_as_letters() {
    assert_eq!(letter_count("Zoë"), 3, "Zoë");
    assert_eq!(letter_count("naïve café"), 9, "naïve café");
    assert_eq!(letter_count("Straße"), 6, "Straße");
}

#[test]
fn digits_punctuation_and_emoji_are_not_letters() {
    assert_eq!(letter_count("R2-D2!"), 2);
    assert_eq!(letter_count("42 🦀"), 0);
}

#[test]
fn words_can_be_separated_by_any_amount_of_whitespace() {
    assert_eq!(word_count("one two three"), 3);
    assert_eq!(
        word_count("one  two\tthree\nfour"),
        4,
        "double space, tab, newline"
    );
    assert_eq!(word_count("  padded  "), 1, "spaces at both ends");
}

#[test]
fn empty_or_blank_text_has_no_words() {
    assert_eq!(word_count(""), 0, "empty text");
    assert_eq!(word_count("   "), 0, "only spaces");
}

#[test]
fn widest_line_includes_the_last_line() {
    assert_eq!(widest_line("one\nthree"), 5, "last line is the widest");
    assert_eq!(widest_line("single line"), 11, "no line break at all");
    assert_eq!(widest_line("first\nto\n"), 5, "text ending in a line break");
    assert_eq!(widest_line(""), 0);
}

#[test]
fn widest_line_is_measured_in_characters_not_bytes() {
    assert_eq!(
        widest_line("żółć\nabcde"),
        5,
        "żółć is 4 characters, abcde is 5"
    );
    assert_eq!(
        widest_line("🦀🦀\nabc"),
        3,
        "two crabs are narrower than abc"
    );
}
