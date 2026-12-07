use l3_signal_box::{Signal, UnknownCode};

#[test]
fn known_codes_decode_to_their_signals() {
    assert_eq!(Signal::from_code(0), Ok(Signal::Stop));
    assert_eq!(Signal::from_code(1), Ok(Signal::Caution));
    assert_eq!(Signal::from_code(2), Ok(Signal::DoubleCaution));
    assert_eq!(Signal::from_code(3), Ok(Signal::Clear));
}

#[test]
fn the_first_code_past_the_end_is_an_error_not_a_panic() {
    assert_eq!(Signal::from_code(5), Err(UnknownCode(5)));
}

#[test]
fn the_largest_byte_is_an_error_not_a_panic() {
    assert_eq!(Signal::from_code(255), Err(UnknownCode(255)));
}

#[test]
fn as_u8_gives_each_signal_its_code_on_the_line() {
    assert_eq!(Signal::Stop as u8, 0);
    assert_eq!(Signal::Caution as u8, 1);
    assert_eq!(Signal::DoubleCaution as u8, 2);
    assert_eq!(Signal::Clear as u8, 3);
    assert_eq!(Signal::Shunt as u8, 4);
}
