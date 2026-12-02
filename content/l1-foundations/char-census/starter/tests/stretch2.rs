use l1_char_census::stretch2::{letter_frequencies, letter_percentage, most_common_letter};

/// Looks up the count for one letter in a frequency table.
fn count_of(table: [u32; 26], letter: char) -> u32 {
    table[(letter as u8 - b'a') as usize]
}

#[test]
fn counts_upper_and_lower_case_together() {
    let table = letter_frequencies("AbBa");
    assert_eq!(count_of(table, 'a'), 2, "a");
    assert_eq!(count_of(table, 'b'), 2, "b");
    assert_eq!(table.iter().sum::<u32>(), 4, "total letters counted");
}

#[test]
fn skips_spaces_digits_and_punctuation() {
    let table = letter_frequencies("Hello, World 42!");
    assert_eq!(count_of(table, 'l'), 3, "l");
    assert_eq!(count_of(table, 'o'), 2, "o");
    assert_eq!(count_of(table, 'z'), 0, "z");
    assert_eq!(table.iter().sum::<u32>(), 10, "total letters counted");
}

#[test]
fn accented_letters_are_left_out_of_the_table() {
    let table = letter_frequencies("déjà vu, ţară");
    assert_eq!(count_of(table, 'd'), 1, "d");
    assert_eq!(count_of(table, 'c'), 0, "c (there is no c in the text)");
    assert_eq!(
        table.iter().sum::<u32>(),
        6,
        "only d, j, v, u, a and r are plain a-z letters"
    );
}

#[test]
fn most_common_letter_ties_go_to_the_earlier_letter() {
    assert_eq!(most_common_letter("banana"), 'a');
    assert_eq!(most_common_letter("abba"), 'a', "a and b both appear twice");
    assert_eq!(
        most_common_letter("Zebra Zoo"),
        'o',
        "o and z both appear twice"
    );
}

#[test]
fn text_without_letters_has_no_most_common_letter() {
    assert_eq!(most_common_letter(""), '?');
    assert_eq!(most_common_letter("1 + 1 = 2"), '?');
}

#[test]
fn percentage_is_rounded_down_not_wiped_out() {
    assert_eq!(letter_percentage("abc"), 100);
    assert_eq!(letter_percentage("ab12"), 50);
    assert_eq!(letter_percentage("ab1"), 66);
}

#[test]
fn percentage_counts_characters_and_copes_with_empty_text() {
    assert_eq!(
        letter_percentage("é1"),
        50,
        "one letter out of two characters"
    );
    assert_eq!(
        letter_percentage("🦀🦀🦀a"),
        25,
        "one letter out of four characters"
    );
    assert_eq!(letter_percentage(""), 0, "empty text");
}
