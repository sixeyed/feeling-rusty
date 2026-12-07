//! Bug report: signal 4 lit Clear on the panel when the line sent Shunt.

use l3_signal_box::Signal;

#[test]
fn code_4_decodes_to_shunt() {
    assert_eq!(Signal::from_code(4), Ok(Signal::Shunt));
}

#[test]
fn shunt_comes_back_as_shunt_after_a_round_trip() {
    assert_eq!(Signal::from_code(Signal::Shunt as u8), Ok(Signal::Shunt));
}
