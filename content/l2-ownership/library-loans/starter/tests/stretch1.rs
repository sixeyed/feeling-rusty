use l2_library_loans::stretch1::{return_all, transfer, welcome};

fn shelf_of(titles: &[&str]) -> Vec<String> {
    titles.iter().map(|t| t.to_string()).collect()
}

fn loans_of(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(title, member)| (title.to_string(), member.to_string()))
        .collect()
}

#[test]
fn welcome_puts_the_new_title_at_the_end_of_the_shelf() {
    let mut shelf = shelf_of(&["Emma", "Ulysses"]);
    welcome(&mut shelf, "Dune");
    assert_eq!(shelf, ["Emma", "Ulysses", "Dune"]);
}

#[test]
fn welcome_names_the_first_title_and_counts_the_others() {
    let mut shelf = shelf_of(&["Emma", "Ulysses", "Persuasion"]);
    assert_eq!(welcome(&mut shelf, "Dune"), "Dune joins Emma and 2 others");
}

#[test]
fn transfer_changes_the_member_and_reports_it() {
    let mut loans = loans_of(&[("Dune", "Asha"), ("Emma", "Asha"), ("Ulysses", "Cal")]);
    let note = transfer(&mut loans, 1, "Ben");
    assert_eq!(note, "loan 2 of 3: Emma is now with Ben");
    assert_eq!(
        loans,
        loans_of(&[("Dune", "Asha"), ("Emma", "Ben"), ("Ulysses", "Cal")])
    );
}

#[test]
fn return_all_puts_the_members_titles_back_on_the_shelf() {
    let mut shelf = shelf_of(&["Persuasion"]);
    let mut loans = loans_of(&[("Dune", "Asha"), ("Emma", "Ben"), ("Ulysses", "Asha")]);
    assert_eq!(return_all(&mut shelf, &mut loans, "Asha"), 2);
    assert_eq!(shelf, ["Persuasion", "Dune", "Ulysses"]);
}

#[test]
fn return_all_leaves_other_members_loans_alone() {
    let mut shelf = Vec::new();
    let mut loans = loans_of(&[("Dune", "Asha"), ("Emma", "Ben"), ("Ulysses", "Asha")]);
    return_all(&mut shelf, &mut loans, "Asha");
    assert_eq!(loans, loans_of(&[("Emma", "Ben")]));
}

#[test]
fn return_all_copes_with_back_to_back_loans_by_one_member() {
    let mut shelf = Vec::new();
    let mut loans = loans_of(&[
        ("Dune", "Asha"),
        ("Emma", "Asha"),
        ("Ulysses", "Asha"),
        ("Persuasion", "Ben"),
    ]);
    assert_eq!(return_all(&mut shelf, &mut loans, "Asha"), 3);
    assert_eq!(shelf, ["Dune", "Emma", "Ulysses"]);
    assert_eq!(loans, loans_of(&[("Persuasion", "Ben")]));
}

#[test]
fn return_all_for_a_member_with_no_loans_changes_nothing() {
    let mut shelf = shelf_of(&["Dune"]);
    let mut loans = loans_of(&[("Emma", "Ben")]);
    assert_eq!(return_all(&mut shelf, &mut loans, "Asha"), 0);
    assert_eq!(shelf, ["Dune"]);
    assert_eq!(loans, loans_of(&[("Emma", "Ben")]));
}
