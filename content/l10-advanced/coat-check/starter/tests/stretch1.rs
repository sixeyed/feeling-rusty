use std::rc::Rc;

use l10_coat_check::Carousel;

fn coat(name: &str) -> String {
    name.to_string()
}

#[test]
fn a_new_carousel_has_every_peg_free() {
    let mut carousel: Carousel<String> = Carousel::new(3);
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
        assert_eq!(carousel.hang(coat(name)), Ok(()));
    }
    assert_eq!(carousel.len(), 3);
    assert_eq!(carousel.front(), Some(&coat("duffel")));
    assert_eq!(carousel.hand_back(), Some(coat("duffel")));
    assert_eq!(carousel.hand_back(), Some(coat("parka")));
    assert_eq!(carousel.front(), Some(&coat("mac")));
    assert_eq!(carousel.hand_back(), Some(coat("mac")));
    assert_eq!(carousel.hand_back(), None);
    assert!(carousel.is_empty());
}

#[test]
fn a_full_carousel_hands_the_coat_back() {
    let mut carousel = Carousel::new(2);
    assert_eq!(carousel.hang(coat("duffel")), Ok(()));
    assert_eq!(carousel.hang(coat("parka")), Ok(()));
    assert_eq!(carousel.hang(coat("mac")), Err(coat("mac")));
    assert_eq!(carousel.len(), 2);
    assert_eq!(carousel.hand_back(), Some(coat("duffel")));
    assert_eq!(carousel.hang(coat("mac")), Ok(()));
    assert_eq!(carousel.hand_back(), Some(coat("parka")));
    assert_eq!(carousel.hand_back(), Some(coat("mac")));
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
    let coat = Rc::new("red mac".to_string());
    let mut carousel = Carousel::new(4);
    for _ in 0..3 {
        assert!(carousel.hang(Rc::clone(&coat)).is_ok());
    }
    assert_eq!(Rc::strong_count(&coat), 4);
    let handed_back = carousel.hand_back();
    assert_eq!(
        Rc::strong_count(&coat),
        4,
        "handing back moves the coat out"
    );
    drop(handed_back);
    assert_eq!(Rc::strong_count(&coat), 3);
    drop(carousel);
    assert_eq!(
        Rc::strong_count(&coat),
        1,
        "the carousel was dropped but the coats still on it weren't: does Carousel have a Drop impl?"
    );
}

#[test]
#[should_panic(expected = "a carousel needs at least one peg")]
fn a_carousel_with_no_pegs_is_refused() {
    let _carousel: Carousel<String> = Carousel::new(0);
}
