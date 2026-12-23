use l10_coat_check::Carousel;

/// A carousel of four pegs that has gone round once, holding the coats
/// `"parka"`, `"mac"` and `"anorak"`, in that order from the hatch, with the
/// last of them on the first peg.
fn after_a_busy_evening() -> Carousel<&'static str> {
    let mut carousel = Carousel::new(4);
    for name in ["duffel", "parka", "mac"] {
        assert!(carousel.hang(name).is_ok());
    }
    assert_eq!(carousel.hand_back(), Some("duffel"));
    assert!(carousel.hang("anorak").is_ok());
    carousel
}

#[test]
fn get_finds_a_coat_by_its_place_in_the_queue() {
    let carousel = after_a_busy_evening();
    assert_eq!(carousel.get(0), Some(&"parka"));
    assert_eq!(carousel.get(1), Some(&"mac"));
    assert_eq!(carousel.get(2), Some(&"anorak"));
}

#[test]
fn get_says_none_past_the_end_of_the_queue() {
    let carousel = after_a_busy_evening();
    assert_eq!(carousel.get(3), None);
    assert_eq!(carousel.get(4), None);
    assert_eq!(carousel.get(1_000), None);
    let empty: Carousel<&str> = Carousel::new(2);
    assert_eq!(empty.get(0), None);
}

#[test]
fn get_unchecked_reads_a_coat_the_caller_knows_is_there() {
    let carousel = after_a_busy_evening();
    assert_eq!(carousel.len(), 3);
    // SAFETY: the carousel has three coats, so places 0, 1 and 2 are in it.
    let coats = unsafe {
        [
            carousel.get_unchecked(0),
            carousel.get_unchecked(1),
            carousel.get_unchecked(2),
        ]
    };
    assert_eq!(coats, [&"parka", &"mac", &"anorak"]);
}

#[test]
fn hang_unchecked_hangs_a_coat_when_there_is_room() {
    let mut carousel = after_a_busy_evening();
    assert_eq!(carousel.len(), 3);
    // SAFETY: three coats on four pegs leaves one free.
    unsafe { carousel.hang_unchecked("cagoule") };
    assert_eq!(carousel.len(), 4);
    assert_eq!(carousel.get(3), Some(&"cagoule"));
    assert_eq!(carousel.hand_back(), Some("parka"));
}

#[test]
fn hang_still_refuses_a_coat_when_every_peg_is_taken() {
    let mut carousel = after_a_busy_evening();
    assert_eq!(carousel.hang("cagoule"), Ok(()));
    assert_eq!(carousel.hang("gilet"), Err("gilet"));
    assert_eq!(carousel.len(), 4);
    let mut order = Vec::new();
    while let Some(coat) = carousel.hand_back() {
        order.push(coat);
    }
    assert_eq!(order, ["parka", "mac", "anorak", "cagoule"]);
}
