//! The first test replays the bug report through the panel, and fails until
//! the bug is fixed. The rest pin down what the report says still works: they
//! pass before the fix and must still pass after it.

use l3_signal_box::stretch1::decode;
use l3_signal_box::stretch2::Panel;
use l3_signal_box::{Signal, UnknownCode};

#[test]
fn code_4_from_the_line_lights_shunt_on_the_panel() {
    let mut panel = Panel::new(3);
    assert_eq!(panel.receive(2, 4), Ok(()));
    assert_eq!(panel.show(2), Signal::Shunt);
}

#[test]
fn the_codes_below_the_top_still_decode_as_before() {
    assert_eq!(Signal::from_code(0), Ok(Signal::Stop));
    assert_eq!(Signal::from_code(1), Ok(Signal::Caution));
    assert_eq!(Signal::from_code(2), Ok(Signal::DoubleCaution));
    assert_eq!(Signal::from_code(3), Ok(Signal::Clear));
}

#[test]
fn every_byte_past_the_top_code_is_still_unknown() {
    for code in 5..=255 {
        assert_eq!(Signal::from_code(code), Err(UnknownCode(code)));
    }
}

#[test]
fn shunt_is_still_sent_as_code_4() {
    assert_eq!(Signal::Shunt as u8, 4);
}

#[test]
fn messages_without_the_top_code_still_decode() {
    assert_eq!(
        decode(&[0, 1, 2, 3]),
        Ok(vec![
            Signal::Stop,
            Signal::Caution,
            Signal::DoubleCaution,
            Signal::Clear,
        ])
    );
}
