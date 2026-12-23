use std::rc::Rc;

use l10_coat_check::Peg;

#[test]
fn a_new_peg_is_empty() {
    let peg: Peg<String> = Peg::new();
    assert_eq!(peg.coat(), None);
}

#[test]
fn a_coat_hung_on_the_peg_stays_there() {
    let mut peg = Peg::new();
    assert_eq!(peg.hang("navy duffel".to_string()), Ok(()));
    assert_eq!(peg.coat(), Some(&"navy duffel".to_string()));
    assert_eq!(peg.coat(), Some(&"navy duffel".to_string()));
}

#[test]
fn a_peg_with_a_coat_on_hands_the_next_one_back() {
    let mut peg = Peg::new();
    assert_eq!(peg.hang("navy duffel".to_string()), Ok(()));
    assert_eq!(
        peg.hang("green parka".to_string()),
        Err("green parka".to_string())
    );
    assert_eq!(peg.coat(), Some(&"navy duffel".to_string()));
}

#[test]
fn taking_the_coat_leaves_the_peg_free() {
    let mut peg = Peg::new();
    assert_eq!(peg.take(), None);
    assert_eq!(peg.hang("navy duffel".to_string()), Ok(()));
    assert_eq!(peg.take(), Some("navy duffel".to_string()));
    assert_eq!(peg.coat(), None);
    assert_eq!(peg.take(), None);
    assert_eq!(peg.hang("green parka".to_string()), Ok(()));
    assert_eq!(peg.coat(), Some(&"green parka".to_string()));
}

#[test]
fn dropping_the_peg_drops_its_coat() {
    let coat = Rc::new("red mac".to_string());
    let mut peg = Peg::new();
    assert!(peg.hang(Rc::clone(&coat)).is_ok());
    assert_eq!(Rc::strong_count(&coat), 2, "the peg holds a second handle");
    drop(peg);
    assert_eq!(
        Rc::strong_count(&coat),
        1,
        "the peg was dropped but the coat on it never was: does Peg have a Drop impl?"
    );
}
