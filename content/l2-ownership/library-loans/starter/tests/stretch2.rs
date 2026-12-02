use l2_library_loans::stretch2::{due_notice, longest_title, spine_label};

fn shelf_of(titles: &[&str]) -> Vec<String> {
    titles.iter().map(|t| t.to_string()).collect()
}

#[test]
fn due_notice_hands_back_an_owned_string() {
    let notice: String = due_notice("Dune", 3);
    assert_eq!(notice, "Dune is due back in 3 days");
}

#[test]
fn longest_title_finds_the_longest() {
    let shelf = shelf_of(&["Dune", "Persuasion", "Emma"]);
    assert_eq!(longest_title(&shelf), "Persuasion");
}

#[test]
fn longest_title_prefers_the_first_of_equals() {
    let shelf = shelf_of(&["Dune", "Emma", "Ubik"]);
    assert_eq!(longest_title(&shelf), "Dune");
}

#[test]
fn longest_title_of_an_empty_shelf_is_empty() {
    let shelf: Vec<String> = Vec::new();
    assert_eq!(longest_title(&shelf), "");
}

#[test]
fn longest_title_is_borrowed_from_the_shelf_not_copied() {
    let shelf = shelf_of(&["Dune", "Persuasion", "Emma"]);
    let longest: &str = longest_title(&shelf);
    // Same address as the String on the shelf: no new text was allocated.
    assert_eq!(longest.as_ptr(), shelf[1].as_ptr());
}

#[test]
fn spine_label_trims_spaces_and_cuts_long_titles() {
    assert_eq!(spine_label("  Dune "), "Dune");
    assert_eq!(spine_label("Twelve chars"), "Twelve chars");
    assert_eq!(spine_label("The Left Hand of Darkness"), "The Left Han");
}

#[test]
fn spine_label_is_a_slice_of_the_title_it_was_given() {
    let title = String::from("  The Left Hand of Darkness");
    let label: &str = spine_label(&title);
    // The label starts two bytes into the caller's own String.
    assert_eq!(label.as_ptr(), title[2..].as_ptr());
}
