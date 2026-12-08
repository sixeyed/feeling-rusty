use std::fmt::Display;
use std::mem::size_of;

use l5_pocket_calculator::stretch2::{on_screen, tape, Memory};
use l5_pocket_calculator::Expr;

fn n(value: i64) -> Expr {
    Expr::Number(value)
}

#[test]
fn a_memory_keeps_its_name_and_value() {
    let memory = Memory::new("tax", 20);
    assert_eq!(memory.name(), "tax");
    assert_eq!(memory.value(), 20);
}

#[test]
fn a_memory_owns_its_name() {
    let memory = {
        let typed = String::from("rate");
        Memory::new(&typed, 5)
    };
    assert_eq!(memory.name(), "rate");
}

#[test]
fn a_memory_name_is_a_pointer_and_a_length() {
    // a String would be a pointer, a length and a capacity
    assert_eq!(
        size_of::<Memory>(),
        2 * size_of::<usize>() + size_of::<i64>()
    );
}

#[test]
fn the_tape_prints_each_answer_in_order() {
    let calculations = [
        Expr::sum(n(2), n(3)),
        Expr::quotient(n(1), n(0)),
        Expr::product(n(6), n(7)),
        n(-1),
    ];
    let printed: Box<[i64]> = tape(&calculations);
    assert_eq!(*printed, [5, 42, -1]);
    assert_eq!(printed.len(), 3);
    assert_eq!(size_of::<Box<[i64]>>(), 2 * size_of::<usize>());
    assert!(tape(&[]).is_empty());
}

#[test]
fn the_screen_right_aligns_a_number() {
    assert_eq!(on_screen(&1234), "        1234");
    assert_eq!(on_screen(&-5), "          -5");
}

#[test]
fn the_screen_shows_text_without_owning_it() {
    assert_eq!(on_screen::<str>("Error"), "       Error");
    let memory = Memory::new("tax", 20);
    assert_eq!(on_screen(memory.name()), "         tax");
}

#[test]
fn the_screen_shows_anything_behind_a_dyn_display() {
    let shown: &dyn Display = &99;
    assert_eq!(on_screen(shown), "          99");
}
