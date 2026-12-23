mod common;

use common::{drops_in, Tally};
use l10_coat_check::Peg;

#[test]
fn a_new_peg_is_empty() {
    let peg: Peg<&str> = Peg::new();
    assert_eq!(peg.coat(), None);
}

#[test]
fn a_coat_hung_on_the_peg_stays_there() {
    let mut peg = Peg::new();
    assert_eq!(peg.hang("navy duffel"), Ok(()));
    assert_eq!(peg.coat(), Some(&"navy duffel"));
    assert_eq!(peg.coat(), Some(&"navy duffel"));
}

#[test]
fn a_peg_with_a_coat_on_hands_the_next_one_back() {
    let mut peg = Peg::new();
    assert_eq!(peg.hang("navy duffel"), Ok(()));
    assert_eq!(peg.hang("green parka"), Err("green parka"));
    assert_eq!(peg.coat(), Some(&"navy duffel"));
}

#[test]
fn taking_the_coat_leaves_the_peg_free() {
    let mut peg = Peg::new();
    assert_eq!(peg.take(), None);
    assert_eq!(peg.hang("navy duffel"), Ok(()));
    assert_eq!(peg.take(), Some("navy duffel"));
    assert_eq!(peg.coat(), None);
    assert_eq!(peg.take(), None);
    assert_eq!(peg.hang("green parka"), Ok(()));
    assert_eq!(peg.coat(), Some(&"green parka"));
}

#[test]
fn dropping_the_peg_drops_its_coat_once() {
    let mut peg = Peg::new();
    assert!(peg.hang(Tally("red mac")).is_ok());
    let dropped = drops_in(|| drop(peg));
    assert_eq!(
        dropped, 1,
        "dropping the peg should drop the coat on it exactly once: does Peg have a Drop impl?"
    );
}
