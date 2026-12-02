use l1_receipt_printer::{audit_line, format_line, format_receipt};

#[test]
fn long_names_are_cut_to_20_characters() {
    assert_eq!(
        format_line("Extra mature farmhouse cheddar", 475),
        "Extra mature farmhou    4.75"
    );
}

#[test]
fn a_name_of_exactly_20_characters_is_untouched() {
    assert_eq!(
        format_line("Twenty characters ok", 100),
        "Twenty characters ok    1.00"
    );
}

#[test]
fn accented_names_are_padded_by_characters_not_bytes() {
    assert_eq!(
        format_line("Crème fraîche", 210),
        "Crème fraîche           2.10"
    );
    assert_eq!(
        format_line("Jalapeño & lime houmous dip", 199),
        "Jalapeño & lime houm    1.99"
    );
}

#[test]
fn receipt_stays_lined_up_with_awkward_names() {
    let receipt = format_receipt(
        "DELI",
        &[
            ("Crème fraîche", 210),
            ("Extra mature farmhouse cheddar", 475),
        ],
    );
    for line in receipt.lines() {
        assert_eq!(line.chars().count(), 28, "line was {line:?}");
    }
}

#[test]
fn audit_line_puts_the_name_in_quotes() {
    assert_eq!(audit_line("Oat milk", 185), "item=\"Oat milk\" pence=185");
}

#[test]
fn audit_line_escapes_quotes_inside_the_name() {
    // the name is: 6" nails
    assert_eq!(
        audit_line("6\" nails", 450),
        r#"item="6\" nails" pence=450"#
    );
}

#[test]
fn audit_line_keeps_tabs_and_newlines_on_one_line() {
    assert_eq!(audit_line("Tab\tbar", 1), r#"item="Tab\tbar" pence=1"#);
    assert_eq!(audit_line("Two\nlines", 1), r#"item="Two\nlines" pence=1"#);
}
