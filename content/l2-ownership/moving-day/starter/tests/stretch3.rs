use l2_moving_day::{heaviest, is_packed, load_sheet, total_weight};

fn boxes_of(pairs: &[(&str, u32)]) -> Vec<(String, u32)> {
    pairs.iter().map(|p| (p.0.to_string(), p.1)).collect()
}

#[test]
fn total_weight_adds_up_the_kilos() {
    let boxes = boxes_of(&[("Kitchen #1", 12), ("Loft #2", 20), ("Hall #1", 9)]);
    assert_eq!(total_weight(&boxes), 41);
    assert_eq!(total_weight(&[]), 0);
}

#[test]
fn total_weight_works_on_part_of_the_load() {
    let boxes = boxes_of(&[("Kitchen #1", 12), ("Loft #2", 20), ("Hall #1", 9)]);
    assert_eq!(total_weight(&boxes[..2]), 32);
}

#[test]
fn heaviest_finds_the_first_of_the_heaviest_boxes() {
    let boxes = boxes_of(&[("Kitchen #1", 12), ("Loft #2", 20), ("Hall #1", 20)]);
    assert_eq!(heaviest(&boxes), "Loft #2");
    assert_eq!(heaviest(&boxes[..1]), "Kitchen #1");
    assert_eq!(heaviest(&[]), "");
}

#[test]
fn heaviest_is_borrowed_from_the_boxes_not_copied() {
    let boxes = boxes_of(&[("Kitchen #1", 12), ("Loft #2", 20), ("Hall #1", 9)]);
    let label: &str = heaviest(&boxes);
    // The same text the box owns, at the same address.
    assert_eq!(label.as_ptr(), boxes[1].0.as_ptr());
}

#[test]
fn is_packed_takes_a_plain_str_label() {
    let boxes = boxes_of(&[("Kitchen #1", 12), ("Loft #2", 20)]);
    assert!(is_packed(&boxes, "Loft #2"));
    assert!(!is_packed(&boxes, "Loft #3"));
    assert!(!is_packed(&boxes[..1], "Loft #2"));
}

#[test]
fn load_sheet_sums_up_the_load() {
    let boxes = boxes_of(&[("Kitchen #1", 12), ("Loft #2", 20), ("Hall #1", 9)]);
    assert_eq!(load_sheet(&boxes), "3 boxes, 41 kg, heaviest: Loft #2");
    assert_eq!(load_sheet(&boxes[1..]), "2 boxes, 29 kg, heaviest: Loft #2");
    // Still ours afterwards.
    assert_eq!(boxes.len(), 3);
}
