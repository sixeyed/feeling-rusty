use std::cell::RefCell;
use std::rc::Rc;

use l5_highlighter::{Highlighter, Stats};

#[test]
fn a_highlighter_reports_each_search_and_its_matches() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    assert_eq!(
        *stats.borrow(),
        Stats {
            searches: 0,
            matches: 0,
            last_needle: None
        }
    );
    let highlighter = Highlighter::new("tide").with_stats(&stats);
    highlighter.highlight("tide after tide");
    highlighter.highlight("the tide comes in");
    assert_eq!(stats.borrow().searches, 2);
    assert_eq!(stats.borrow().matches, 3);
}

#[test]
fn a_search_that_finds_nothing_still_counts_as_a_search() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    let highlighter = Highlighter::new("moon").with_stats(&stats);
    highlighter.highlight("the tide comes in");
    assert_eq!(
        *stats.borrow(),
        Stats {
            searches: 1,
            matches: 0,
            last_needle: Some(String::from("moon"))
        }
    );
}

#[test]
fn several_highlighters_add_to_the_same_stats() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    let tide = Highlighter::new("tide").with_stats(&stats);
    let the = Highlighter::with_markers("the", "*", "*").with_stats(&stats);
    let text = "the tide comes in, the tide goes out";
    assert_eq!(
        tide.highlight(text),
        "the [tide] comes in, the [tide] goes out"
    );
    assert_eq!(
        the.highlight(text),
        "*the* tide comes in, *the* tide goes out"
    );
    tide.highlight("dry land");
    assert_eq!(
        *stats.borrow(),
        Stats {
            searches: 3,
            matches: 4,
            last_needle: Some(String::from("tide"))
        }
    );
}

#[test]
fn the_last_needle_is_the_one_searched_for_most_recently() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    let tide = Highlighter::new("tide").with_stats(&stats);
    let moon = Highlighter::new("moon").with_stats(&stats);
    tide.highlight("tide after tide");
    assert_eq!(stats.borrow().last_needle.as_deref(), Some("tide"));
    moon.highlight("tide after tide");
    assert_eq!(stats.borrow().last_needle.as_deref(), Some("moon"));
    tide.matches("tide after tide");
    assert_eq!(stats.borrow().last_needle.as_deref(), Some("moon"));
}

#[test]
fn each_highlighter_holds_its_own_handle_on_the_stats() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    assert_eq!(Rc::strong_count(&stats), 1);
    let tide = Highlighter::new("tide").with_stats(&stats);
    let moon = Highlighter::new("moon").with_stats(&stats);
    assert_eq!(Rc::strong_count(&stats), 3);
    drop(tide);
    drop(moon);
    assert_eq!(Rc::strong_count(&stats), 1);
}

#[test]
fn the_stats_outlive_the_highlighters_and_needles_that_fed_them() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    {
        let needle = String::from("tide");
        let highlighter = Highlighter::new(&needle).with_stats(&stats);
        highlighter.highlight("tide after tide");
    }
    assert_eq!(stats.borrow().matches, 2);
    assert_eq!(stats.borrow().last_needle.as_deref(), Some("tide"));
}

#[test]
fn a_highlighter_without_stats_still_works() {
    let highlighter = Highlighter::new("tide");
    assert_eq!(highlighter.highlight("the tide"), "the [tide]");
}
