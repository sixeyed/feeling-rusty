use l1_char_census::stretch3::{pad_right, rot13, truncate};

#[test]
fn text_that_fits_is_not_truncated() {
    assert_eq!(truncate("hi", 5), "hi");
    assert_eq!(
        truncate("hello", 5),
        "hello",
        "exactly as long as the limit"
    );
    assert_eq!(truncate("café", 4), "café", "4 characters, 5 bytes");
}

#[test]
fn truncated_text_ends_in_an_ellipsis_and_is_exactly_max_characters() {
    assert_eq!(truncate("hello world", 6), "hello…");
    assert_eq!(truncate("hello world", 1), "…");
}

#[test]
fn truncation_never_cuts_a_character_in_half() {
    assert_eq!(truncate("naïve café", 3), "na…");
    assert_eq!(truncate("naïve café", 4), "naï…");
    assert_eq!(truncate("🦀🦀🦀🦀", 3), "🦀🦀…");
}

#[test]
fn padding_is_measured_in_characters() {
    assert_eq!(pad_right("ab", 5), "ab   ");
    assert_eq!(pad_right("café", 6), "café  ");
    assert_eq!(pad_right("", 2), "  ");
}

#[test]
fn text_wider_than_the_padding_width_is_left_alone() {
    assert_eq!(pad_right("lengthy", 3), "lengthy");
    assert_eq!(pad_right("exact", 5), "exact");
}

#[test]
fn rot13_wraps_round_the_end_of_the_alphabet_and_keeps_case() {
    assert_eq!(rot13("abc"), "nop");
    assert_eq!(rot13("xyz"), "klm");
    assert_eq!(rot13("Hello, World!"), "Uryyb, Jbeyq!");
    assert_eq!(rot13(&rot13("Round Trip")), "Round Trip");
}

#[test]
fn rot13_leaves_accents_digits_and_emoji_alone() {
    assert_eq!(rot13("café 🦀"), "pnsé 🦀");
    assert_eq!(rot13("Zoë, 42"), "Mbë, 42");
}
