use l2_library_loans::{add_title, count_titles, is_available, lend, summary};

fn shelf_of(titles: &[&str]) -> Vec<String> {
    titles.iter().map(|t| t.to_string()).collect()
}

fn loan(title: &str, member: &str) -> (String, String) {
    (title.to_string(), member.to_string())
}

#[test]
fn counting_titles_only_borrows_the_shelf() {
    let shelf = shelf_of(&["Dune", "Emma"]);
    assert_eq!(count_titles(&shelf), 2);
    // The shelf is still ours, so we can count it again.
    assert_eq!(count_titles(&shelf), 2);
}

#[test]
fn is_available_takes_a_plain_str_title() {
    let shelf = shelf_of(&["Dune", "Emma"]);
    assert!(is_available(&shelf, "Emma"));
    assert!(!is_available(&shelf, "Ulysses"));
    assert_eq!(shelf, ["Dune", "Emma"]);
}

#[test]
fn add_title_changes_the_callers_shelf() {
    let mut shelf = shelf_of(&["Dune"]);
    add_title(&mut shelf, "Emma");
    add_title(&mut shelf, "Ulysses");
    assert_eq!(shelf, ["Dune", "Emma", "Ulysses"]);
}

#[test]
fn lend_moves_the_title_from_the_shelf_to_the_loans() {
    let mut shelf = shelf_of(&["Dune", "Emma", "Ulysses"]);
    let mut loans = Vec::new();
    assert!(lend(&mut shelf, &mut loans, "Emma", "Asha"));
    assert_eq!(shelf, ["Dune", "Ulysses"]);
    assert_eq!(loans, [loan("Emma", "Asha")]);
}

#[test]
fn lend_refuses_a_title_that_is_not_on_the_shelf() {
    let mut shelf = shelf_of(&["Dune"]);
    let mut loans = vec![loan("Emma", "Asha")];
    assert!(!lend(&mut shelf, &mut loans, "Emma", "Ben"));
    assert_eq!(shelf, ["Dune"]);
    assert_eq!(loans, [loan("Emma", "Asha")]);
}

#[test]
fn summary_lists_the_shelf_and_counts_the_loans() {
    let mut shelf = shelf_of(&["Dune", "Emma", "Ulysses"]);
    let mut loans = Vec::new();
    lend(&mut shelf, &mut loans, "Dune", "Asha");
    assert_eq!(
        summary(&shelf, &loans),
        "On the shelf (2): Emma, Ulysses. Out on loan: 1."
    );
    // summary only looked: both collections are still usable.
    assert_eq!(count_titles(&shelf), 2);
    assert_eq!(loans.len(), 1);
}
