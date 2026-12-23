mod common;

use common::{drops_in, Tally};
use l10_coat_check::Carousel;

#[test]
fn a_new_carousel_has_every_peg_free() {
    let mut carousel: Carousel<&str> = Carousel::new(3);
    assert_eq!(carousel.capacity(), 3);
    assert_eq!(carousel.len(), 0);
    assert!(carousel.is_empty());
    assert_eq!(carousel.front(), None);
    assert_eq!(carousel.hand_back(), None);
}

#[test]
fn coats_come_back_in_the_order_they_were_hung() {
    let mut carousel = Carousel::new(4);
    for name in ["duffel", "parka", "mac"] {
        assert_eq!(carousel.hang(name), Ok(()));
    }
    assert_eq!(carousel.len(), 3);
    assert_eq!(carousel.front(), Some(&"duffel"));
    assert_eq!(carousel.hand_back(), Some("duffel"));
    assert_eq!(carousel.hand_back(), Some("parka"));
    assert_eq!(carousel.front(), Some(&"mac"));
    assert_eq!(carousel.hand_back(), Some("mac"));
    assert_eq!(carousel.hand_back(), None);
    assert!(carousel.is_empty());
}

#[test]
fn a_full_carousel_hands_the_coat_back() {
    let mut carousel = Carousel::new(2);
    assert_eq!(carousel.hang("duffel"), Ok(()));
    assert_eq!(carousel.hang("parka"), Ok(()));
    assert_eq!(carousel.hang("mac"), Err("mac"));
    assert_eq!(carousel.len(), 2);
    assert_eq!(carousel.hand_back(), Some("duffel"));
    assert_eq!(carousel.hang("mac"), Ok(()));
    assert_eq!(carousel.hand_back(), Some("parka"));
    assert_eq!(carousel.hand_back(), Some("mac"));
}

#[test]
fn the_queue_goes_round_the_ring_many_times() {
    let mut carousel = Carousel::new(3);
    assert_eq!(carousel.hang(0), Ok(()));
    assert_eq!(carousel.hang(1), Ok(()));
    for next in 2..12 {
        assert_eq!(carousel.hang(next), Ok(()), "hanging coat {next}");
        assert_eq!(carousel.hang(99), Err(99), "the ring is full");
        assert_eq!(carousel.hand_back(), Some(next - 2));
        assert_eq!(carousel.front(), Some(&(next - 1)));
        assert_eq!(carousel.len(), 2);
    }
}

#[test]
fn every_coat_is_dropped_once_and_only_once() {
    let mut carousel = Carousel::new(4);
    for name in ["duffel", "parka", "mac"] {
        assert!(carousel.hang(Tally(name)).is_ok());
    }
    let mut handed_back = None;
    let dropped = drops_in(|| handed_back = carousel.hand_back());
    assert_eq!(dropped, 0, "handing a coat back shouldn't drop anything");
    assert_eq!(handed_back, Some(Tally("duffel")));
    assert_eq!(drops_in(|| drop(handed_back)), 1);
    assert_eq!(
        drops_in(|| drop(carousel)),
        2,
        "two coats were still hanging, so dropping the carousel should drop two: fewer means it doesn't drop its coats, more means it dropped one that had been handed back"
    );
}

#[test]
#[should_panic(expected = "a carousel needs at least one peg")]
fn a_carousel_with_no_pegs_is_refused() {
    let _carousel: Carousel<&str> = Carousel::new(0);
}
