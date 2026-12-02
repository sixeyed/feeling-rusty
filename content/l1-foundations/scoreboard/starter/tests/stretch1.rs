use l1_scoreboard::{ranked, running_totals, top_n};

#[test]
fn running_totals_has_one_entry_per_round() {
    assert_eq!(running_totals(&[4, 7, 0, 12, 3]), vec![4, 11, 11, 23, 26]);
}

#[test]
fn running_totals_can_go_down_as_well_as_up() {
    assert_eq!(running_totals(&[5, -8, 2]), vec![5, -3, -1]);
}

#[test]
fn running_totals_of_no_rounds_is_empty() {
    assert_eq!(running_totals(&[]), Vec::<i32>::new());
}

#[test]
fn ranked_sorts_highest_first_and_keeps_duplicates() {
    assert_eq!(ranked(&[4, 12, -3, 7, 12]), vec![12, 12, 7, 4, -3]);
}

#[test]
fn ranked_leaves_the_original_scores_in_round_order() {
    let scores = [4, 12, -3, 7];
    let _ = ranked(&scores);
    assert_eq!(scores, [4, 12, -3, 7]);
}

#[test]
fn top_n_gives_the_n_highest_scores() {
    assert_eq!(top_n(&[4, 12, -3, 7, 9], 3), vec![12, 9, 7]);
    assert_eq!(top_n(&[4, 12, -3, 7, 9], 0), Vec::<i32>::new());
}

#[test]
fn top_n_gives_everything_when_n_is_more_than_the_number_of_scores() {
    assert_eq!(top_n(&[4, 12], 5), vec![12, 4]);
    assert_eq!(top_n(&[], 3), Vec::<i32>::new());
}
