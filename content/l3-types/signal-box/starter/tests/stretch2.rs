use l3_signal_box::stretch2::{LineError, Panel};
use l3_signal_box::Signal;

#[test]
fn a_new_panel_shows_stop_on_every_signal() {
    let panel = Panel::new(3);
    assert_eq!(panel.show(1), Signal::Stop);
    assert_eq!(panel.show(2), Signal::Stop);
    assert_eq!(panel.show(3), Signal::Stop);
}

#[test]
fn the_entry_signal_is_signal_one() {
    let mut panel = Panel::new(4);
    assert_eq!(panel.entry_signal(), Signal::Stop);
    assert_eq!(panel.receive(1, 3), Ok(()));
    assert_eq!(panel.receive(2, 1), Ok(()));
    assert_eq!(panel.entry_signal(), Signal::Clear);
    assert_eq!(panel.show(2), Signal::Caution);
}

#[test]
#[should_panic(expected = "a panel needs at least one signal")]
fn a_panel_with_no_signals_is_a_bug() {
    Panel::new(0);
}

#[test]
#[should_panic(expected = "there is no signal 5 on this panel")]
fn asking_for_a_signal_past_the_end_is_a_bug() {
    let panel = Panel::new(4);
    panel.show(5);
}

#[test]
#[should_panic(expected = "there is no signal 0 on this panel")]
fn asking_for_signal_zero_is_a_bug() {
    let panel = Panel::new(4);
    panel.show(0);
}

#[test]
fn a_bad_signal_number_from_the_line_is_an_error() {
    let mut panel = Panel::new(4);
    assert_eq!(panel.receive(9, 1), Err(LineError::NoSuchSignal(9)));
    assert_eq!(panel.receive(0, 1), Err(LineError::NoSuchSignal(0)));
    assert_eq!(panel.entry_signal(), Signal::Stop);
}

#[test]
fn a_bad_code_from_the_line_is_an_error() {
    let mut panel = Panel::new(4);
    assert_eq!(panel.receive(2, 77), Err(LineError::BadCode(77)));
    assert_eq!(panel.show(2), Signal::Stop);
}
