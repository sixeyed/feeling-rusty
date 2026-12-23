mod common;

use common::{drops_in, Tally};
use l10_coat_check::Carousel;

const DRIFTED: &str = "count_coats() and len() disagree: a peg outside the queue still holds a coat, or one in it is empty";

/// Hands back every coat, oldest first, checking at each step that the
/// count the carousel keeps matches the coats actually on its pegs.
fn hand_back_all(carousel: &mut Carousel<&'static str>) -> Vec<&'static str> {
    let mut coats = Vec::new();
    assert_eq!(carousel.count_coats(), carousel.len(), "{DRIFTED}");
    while let Some(coat) = carousel.hand_back() {
        coats.push(coat);
        assert_eq!(carousel.count_coats(), carousel.len(), "{DRIFTED}");
    }
    coats
}

fn hung(capacity: usize, names: &[&'static str]) -> Carousel<&'static str> {
    let mut carousel = Carousel::new(capacity);
    for name in names {
        assert!(carousel.hang(*name).is_ok());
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
    assert_eq!(carousel.count_coats(), 3, "{DRIFTED}");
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
    assert!(carousel.hang("duffel").is_ok());
    assert!(carousel.hang("parka").is_ok());
    assert_eq!(hand_back_all(&mut carousel), ["duffel", "parka"]);
}

#[test]
fn coats_hung_after_passing_over_join_the_back_of_the_queue() {
    let mut carousel = hung(4, &["duffel", "parka"]);
    carousel.pass_over();
    assert!(carousel.hang("mac").is_ok());
    assert!(carousel.hang("anorak").is_ok());
    assert!(carousel.is_full());
    assert_eq!(
        hand_back_all(&mut carousel),
        ["parka", "duffel", "mac", "anorak"]
    );
}

#[test]
fn passing_over_never_loses_a_coat() {
    let mut carousel = Carousel::new(4);
    assert!(carousel.hang(Tally("red mac")).is_ok());
    assert!(carousel.hang(Tally("parka")).is_ok());
    let dropped = drops_in(|| {
        carousel.pass_over();
        assert!(carousel.hang(Tally("anorak")).is_ok());
        assert!(carousel.hang(Tally("cagoule")).is_ok());
    });
    assert_eq!(dropped, 0, "passing over shouldn't drop a coat");
    assert_eq!(carousel.count_coats(), 4, "{DRIFTED}");
    assert_eq!(
        drops_in(|| drop(carousel)),
        4,
        "four coats were hanging, so dropping the carousel should drop four: fewer means one was written over while it was still on its peg"
    );
}
