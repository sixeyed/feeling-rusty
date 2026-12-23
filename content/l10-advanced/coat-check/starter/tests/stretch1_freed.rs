// The counting allocator stands between the program and Miri's own view of
// the heap, and Miri finds leaks for itself, so this file is for the stable
// toolchain only.
#![cfg(not(miri))]

mod counting;

use counting::bytes_left_by;
use l10_coat_check::Carousel;

const LEAKED: &str =
    "the carousel's pegs were never freed: does Drop turn the pointer back into a boxed slice?";

#[test]
fn dropping_an_empty_carousel_frees_its_pegs() {
    let left = bytes_left_by(|| {
        let carousel: Carousel<&str> = Carousel::new(4);
        drop(carousel);
    });
    assert_eq!(left, 0, "{LEAKED}");
}

#[test]
fn dropping_a_carousel_with_coats_on_frees_its_pegs() {
    let left = bytes_left_by(|| {
        let mut carousel = Carousel::new(4);
        for name in ["duffel", "parka", "mac"] {
            assert!(carousel.hang(name).is_ok());
        }
        assert_eq!(carousel.hand_back(), Some("duffel"));
        drop(carousel);
    });
    assert_eq!(left, 0, "{LEAKED}");
}
