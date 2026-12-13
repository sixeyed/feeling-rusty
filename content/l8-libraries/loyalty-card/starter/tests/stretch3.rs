use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use l8_loyalty_card::{Card, Price};

/// Buys a round of `drinks` on a card with `stamps` stamps, on a thread of its
/// own, and waits up to two seconds for the free drinks and the stamps left.
/// Arithmetic answers in microseconds; a loop over four billion drinks takes
/// far longer than two seconds.
fn round_within_two_seconds(stamps: u32, drinks: u32) -> (u32, u32) {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut card = Card::with_stamps(stamps);
        let free = card.buy_round(drinks);
        let _ = sender.send((free, card.stamps()));
    });
    match receiver.recv_timeout(Duration::from_secs(2)) {
        Ok(answer) => answer,
        Err(RecvTimeoutError::Timeout) => panic!(
            "buy_round({drinks}) on a card with {stamps} stamps was still going after 2 seconds: \
             work it out with arithmetic, not a loop"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!(
            "buy_round({drinks}) on a card with {stamps} stamps panicked: its message is above"
        ),
    }
}

#[test]
fn a_small_round_earns_a_stamp_a_drink() {
    let mut card = Card::new();
    assert_eq!(card.buy_round(3), 0);
    assert_eq!(card.stamps(), 3);
}

#[test]
fn a_round_that_fills_the_card_has_no_free_drink_yet() {
    let mut card = Card::with_stamps(5);
    assert_eq!(card.buy_round(4), 0);
    assert_eq!(card.stamps(), 9);
}

#[test]
fn a_round_on_a_full_card_starts_with_a_free_drink() {
    let mut card = Card::with_stamps(9);
    assert_eq!(card.buy_round(3), 1);
    assert_eq!(card.stamps(), 2);
}

#[test]
fn a_big_round_can_have_more_than_one_free_drink() {
    let mut card = Card::with_stamps(4);
    assert_eq!(card.buy_round(23), 2);
    assert_eq!(card.stamps(), 7);
}

#[test]
fn an_empty_round_changes_nothing() {
    let mut card = Card::with_stamps(9);
    assert_eq!(card.buy_round(0), 0);
    assert_eq!(card.stamps(), 9);
}

#[test]
fn the_biggest_round_there_can_be_adds_up_at_once() {
    assert_eq!(round_within_two_seconds(9, u32::MAX), (429_496_730, 4));
}

#[test]
fn a_round_is_the_same_as_buying_one_drink_at_a_time() {
    for stamps in 0..=9 {
        for drinks in 0..=25 {
            let mut one_at_a_time = Card::with_stamps(stamps);
            let free = (0..drinks)
                .filter(|_| one_at_a_time.buy() == Price::Free)
                .count();
            let mut round = Card::with_stamps(stamps);
            let free_in_round = round.buy_round(drinks);
            assert_eq!(
                (free_in_round as usize, round.stamps()),
                (free, one_at_a_time.stamps()),
                "{drinks} drinks on a card with {stamps} stamps"
            );
        }
    }
}
