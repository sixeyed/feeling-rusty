use l3_signal_box::stretch1::{decode, BadByte};
use l3_signal_box::Signal;

#[test]
fn a_good_message_decodes_in_order() {
    assert_eq!(
        decode(&[3, 2, 1, 0, 1]),
        Ok(vec![
            Signal::Clear,
            Signal::DoubleCaution,
            Signal::Caution,
            Signal::Stop,
            Signal::Caution,
        ])
    );
}

#[test]
fn an_empty_message_decodes_to_no_signals() {
    assert_eq!(decode(&[]), Ok(vec![]));
}

#[test]
fn a_bad_byte_is_an_error_not_skipped() {
    assert_eq!(
        decode(&[0, 9, 1]),
        Err(BadByte {
            position: 1,
            code: 9
        })
    );
}

#[test]
fn a_bad_first_byte_is_at_position_zero() {
    assert_eq!(
        decode(&[200, 1, 2]),
        Err(BadByte {
            position: 0,
            code: 200
        })
    );
}

#[test]
fn a_bad_last_byte_is_still_reported() {
    assert_eq!(
        decode(&[3, 3, 3, 7]),
        Err(BadByte {
            position: 3,
            code: 7
        })
    );
}

#[test]
fn only_the_first_of_several_bad_bytes_is_reported() {
    assert_eq!(
        decode(&[1, 2, 66, 0, 99, 3]),
        Err(BadByte {
            position: 2,
            code: 66
        })
    );
}
