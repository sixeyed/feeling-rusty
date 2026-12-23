// The counting allocator stands between the program and Miri's own view of
// the heap, and Miri finds leaks for itself, so this file is for the stable
// toolchain only.
#![cfg(not(miri))]

mod counting;

use counting::bytes_left_by;
use l10_coat_check::Peg;

#[test]
fn dropping_an_empty_peg_frees_its_box() {
    let left = bytes_left_by(|| {
        let peg: Peg<&str> = Peg::new();
        drop(peg);
    });
    assert_eq!(
        left, 0,
        "the peg's box was never freed: does Drop turn the pointer back into a Box?"
    );
}

#[test]
fn dropping_a_peg_with_a_coat_on_frees_its_box() {
    let left = bytes_left_by(|| {
        let mut peg = Peg::new();
        assert!(peg.hang("navy duffel").is_ok());
        drop(peg);
    });
    assert_eq!(
        left, 0,
        "the peg's box was never freed: does Drop turn the pointer back into a Box?"
    );
}

#[test]
fn a_peg_emptied_before_it_is_dropped_still_frees_its_box() {
    let left = bytes_left_by(|| {
        let mut peg = Peg::new();
        assert!(peg.hang("navy duffel").is_ok());
        assert_eq!(peg.take(), Some("navy duffel"));
        drop(peg);
    });
    assert_eq!(
        left, 0,
        "the peg's box was never freed: does Drop turn the pointer back into a Box?"
    );
}
