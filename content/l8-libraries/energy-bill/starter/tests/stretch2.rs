use l8_energy_bill::{format_pounds, instalments, parse_pounds};

#[test]
fn instalments_add_up_to_the_total() {
    for (total, months) in [(10_000, 12), (10_010, 12), (999, 7), (1, 3)] {
        let paid: u64 = instalments(total, months).iter().sum();
        assert_eq!(paid, total, "{total}p over {months} months");
    }
}

#[test]
fn the_odd_pennies_go_in_the_first_instalments() {
    let mut expected = vec![834; 4];
    expected.extend([833; 8]);
    assert_eq!(
        instalments(10_000, 12),
        expected,
        "£100.00 over 12 months is 833p a month with 4p over"
    );
}

#[test]
fn no_months_gives_no_instalments() {
    assert_eq!(instalments(5_000, 0), Vec::<u64>::new());
}

#[test]
fn awkward_amounts_read_back_exactly() {
    for pence in [29, 57, 58, 113, 115, 116, 4_007, 1_000_007] {
        let text = format_pounds(pence);
        assert_eq!(parse_pounds(&text), Some(pence), "reading {text}");
    }
}

#[test]
fn text_that_isnt_an_amount_is_refused() {
    for text in [
        "12.34", "£12", "£12.3", "£12.345", "£.50", "£-1.00", "£1e3", "£12.3x",
    ] {
        assert_eq!(parse_pounds(text), None, "reading {text:?}");
    }
}
