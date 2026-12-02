use l2_moving_day::{load, transfer, unload};

fn list_of(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn load_puts_the_item_at_the_back_of_the_van() {
    let mut van = list_of(&["sofa"]);
    load(&mut van, String::from("piano"));
    assert_eq!(van, ["sofa", "piano"]);
}

#[test]
fn a_loaded_item_keeps_its_heap_buffer() {
    let mut van = Vec::new();
    let item = String::from("grandfather clock");
    // Where the text lives on the heap.
    let text_address = item.as_ptr();
    load(&mut van, item);
    // The String in the van points at the very same text: it was moved, not copied.
    assert_eq!(van[0].as_ptr(), text_address);
}

#[test]
fn moving_a_huge_string_copies_three_words_not_the_text() {
    let item = "bubble wrap ".repeat(10_000);
    // Pointer, length, capacity: that is all there is of a String on the stack,
    // however much text it owns on the heap.
    assert_eq!(
        std::mem::size_of_val(&item),
        3 * std::mem::size_of::<usize>()
    );
    let text_address = item.as_ptr();
    let mut van = Vec::new();
    load(&mut van, item);
    assert_eq!(van[0].len(), 120_000);
    assert_eq!(van[0].as_ptr(), text_address);
}

#[test]
fn unload_takes_the_item_out_and_closes_the_gap() {
    let mut van = list_of(&["sofa", "piano", "lamp"]);
    assert_eq!(unload(&mut van, 1), "piano");
    assert_eq!(van, ["sofa", "lamp"]);
}

#[test]
fn an_item_moved_into_the_van_and_back_out_never_changes_address() {
    let mut van = list_of(&["sofa"]);
    let item = String::from("grandfather clock");
    let text_address = item.as_ptr();
    load(&mut van, item);
    let back_again = unload(&mut van, 1);
    assert_eq!(back_again, "grandfather clock");
    assert_eq!(back_again.as_ptr(), text_address);
}

#[test]
fn transfer_empties_one_van_into_the_back_of_the_other() {
    let mut small = list_of(&["lamp", "rug"]);
    let mut large = list_of(&["sofa"]);
    transfer(&mut small, &mut large);
    assert_eq!(large, ["sofa", "lamp", "rug"]);
    assert!(small.is_empty());
}

#[test]
fn transferred_items_keep_their_heap_buffers() {
    let mut small = list_of(&["lamp", "rug"]);
    let mut large = list_of(&["sofa"]);
    let lamp_address = small[0].as_ptr();
    let rug_address = small[1].as_ptr();
    transfer(&mut small, &mut large);
    assert_eq!(large[1].as_ptr(), lamp_address);
    assert_eq!(large[2].as_ptr(), rug_address);
}
