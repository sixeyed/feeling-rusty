use l2_library_loans::stretch3::{
    catalogue_name, fine_for, fine_notice, most_overdue, total_fines,
};

fn loans_of(pairs: &[(&str, u32)]) -> Vec<(String, u32)> {
    pairs
        .iter()
        .map(|(title, days)| (title.to_string(), *days))
        .collect()
}

#[test]
fn no_fine_for_the_first_fourteen_days() {
    assert_eq!(fine_for(0), 0);
    assert_eq!(fine_for(14), 0);
}

#[test]
fn fine_grows_by_twenty_pence_a_day() {
    assert_eq!(fine_for(15), 20);
    assert_eq!(fine_for(20), 120);
}

#[test]
fn fine_is_capped_at_five_pounds() {
    assert_eq!(fine_for(39), 500);
    assert_eq!(fine_for(365), 500);
}

#[test]
fn catalogue_name_borrows_the_title() {
    let title = String::from(" Dune ");
    assert_eq!(catalogue_name(&title), "DUNE");
    // Still ours afterwards.
    assert_eq!(title, " Dune ");
}

#[test]
fn fine_notice_uses_the_title_twice() {
    assert_eq!(
        fine_notice("Dune", 20),
        "DUNE: 20 days out, fine 120p. Please return Dune."
    );
}

#[test]
fn total_fines_adds_up_and_leaves_the_loans_alone() {
    let loans = loans_of(&[("Dune", 20), ("Emma", 3), ("Ulysses", 100)]);
    assert_eq!(total_fines(&loans), 620);
    assert_eq!(
        loans,
        loans_of(&[("Dune", 20), ("Emma", 3), ("Ulysses", 100)])
    );
    assert_eq!(total_fines(&[]), 0);
}

#[test]
fn most_overdue_is_borrowed_from_the_loans_not_copied() {
    let loans = loans_of(&[("Dune", 20), ("Ulysses", 100), ("Emma", 100)]);
    let title: &str = most_overdue(&loans);
    assert_eq!(title, "Ulysses");
    // Same address as the String inside the loan.
    assert_eq!(title.as_ptr(), loans[1].0.as_ptr());
    assert_eq!(most_overdue(&[]), "");
}
