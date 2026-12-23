use std::rc::Rc;

use l10_coat_check::Carousel;

/// Hands back every coat, oldest first, checking at each step that the
/// count the carousel keeps matches the coats actually on its pegs.
fn hand_back_all(carousel: &mut Carousel<String>) -> Vec<String> {
    let mut coats = Vec::new();
    assert_eq!(carousel.count_coats(), carousel.len());
    while let Some(coat) = carousel.hand_back() {
        coats.push(coat);
        assert_eq!(carousel.count_coats(), carousel.len());
    }
    coats
}

fn hung(capacity: usize, names: &[&str]) -> Carousel<String> {
    let mut carousel = Carousel::new(capacity);
    for name in names {
        assert!(carousel.hang(name.to_string()).is_ok());
    }
    carousel
}

#[test]
fn the_carousel_writes_down_its_invariants() {
    let source = include_str!("../src/lib.rs");
    let documented = source.lines().any(|line| {
        let line = line.trim_start();
        (line.starts_with("///") || line.starts_with("//!"))
            && line.to_lowercase().contains("# invariant")
    });
    assert!(
        documented,
        "src/lib.rs has no `# Invariants` heading in a doc comment: write down what must always be true of a Carousel in its docs"
    );
}

#[test]
fn passing_over_sends_the_coat_at_the_hatch_to_the_back() {
    let mut carousel = hung(4, &["duffel", "parka", "mac"]);
    carousel.pass_over();
    assert_eq!(carousel.len(), 3);
    assert_eq!(carousel.count_coats(), 3);
    assert_eq!(hand_back_all(&mut carousel), ["parka", "mac", "duffel"]);
}

#[test]
fn passing_over_on_a_full_carousel_turns_the_whole_ring() {
    let mut carousel = hung(3, &["duffel", "parka", "mac"]);
    carousel.pass_over();
    carousel.pass_over();
    assert_eq!(hand_back_all(&mut carousel), ["mac", "duffel", "parka"]);
}

#[test]
fn passing_over_an_empty_carousel_changes_nothing() {
    let mut carousel = hung(3, &[]);
    carousel.pass_over();
    assert!(carousel.is_empty());
    assert!(carousel.hang("duffel".to_string()).is_ok());
    assert!(carousel.hang("parka".to_string()).is_ok());
    assert_eq!(hand_back_all(&mut carousel), ["duffel", "parka"]);
}

#[test]
fn coats_hung_after_passing_over_join_the_back_of_the_queue() {
    let mut carousel = hung(4, &["duffel", "parka"]);
    carousel.pass_over();
    assert!(carousel.hang("mac".to_string()).is_ok());
    assert!(carousel.hang("anorak".to_string()).is_ok());
    assert!(carousel.is_full());
    assert_eq!(
        hand_back_all(&mut carousel),
        ["parka", "duffel", "mac", "anorak"]
    );
}

#[test]
fn passing_over_never_loses_a_coat() {
    let coat = Rc::new("red mac".to_string());
    let mut carousel = Carousel::new(4);
    assert!(carousel.hang(Rc::clone(&coat)).is_ok());
    assert!(carousel.hang(Rc::new("parka".to_string())).is_ok());
    carousel.pass_over();
    assert!(carousel.hang(Rc::new("anorak".to_string())).is_ok());
    assert!(carousel.hang(Rc::new("cagoule".to_string())).is_ok());
    assert_eq!(carousel.count_coats(), 4);
    drop(carousel);
    assert_eq!(
        Rc::strong_count(&coat),
        1,
        "the red mac was never dropped: a coat was written over while it was still on its peg"
    );
}
