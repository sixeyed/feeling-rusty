mod common;

use common::field;
use l4_race_results::finishers;
use l4_race_results::stretch1::{average_time, club_all_finished, find_runner, winner};

#[test]
fn winner_is_the_fastest_finisher() {
    let field = field();
    let first_four = &field[..4];
    assert_eq!(winner(first_four).map(|runner| runner.bib), Some(103));
}

#[test]
fn a_dead_heat_goes_to_the_runner_listed_first() {
    // 103 and 105 both ran 1702 seconds.
    let field = field();
    assert_eq!(winner(&field).map(|runner| runner.bib), Some(103));
}

#[test]
fn a_runner_who_did_not_finish_never_wins() {
    let field = field();
    // Bib 102 alone: nobody finished.
    assert!(winner(&field[1..2]).is_none());
    // Bib 102 then 103: 103 wins.
    assert_eq!(winner(&field[1..3]).map(|runner| runner.bib), Some(103));
    assert!(winner(&[]).is_none());
}

#[test]
fn find_runner_finds_a_runner_by_bib() {
    let field = field();
    assert_eq!(
        find_runner(&field, 105).map(|runner| runner.name.as_str()),
        Some("Eve Marsh")
    );
    assert!(find_runner(&field, 999).is_none());
}

#[test]
fn club_all_finished_checks_every_runner_from_the_club() {
    let field = field();
    assert!(club_all_finished(&field, "Riverside Harriers"));
    assert!(!club_all_finished(&field, "Hill Striders"));
    assert!(!club_all_finished(&field, "Canal Runners"));
}

#[test]
fn average_time_is_the_mean_rounded_down() {
    let times = [1865, 1702, 2210, 1702, 2484];
    assert_eq!(average_time(times.iter().copied()), Some(1992));
    assert_eq!(average_time([1500, 1501].iter().copied()), Some(1500));
}

#[test]
fn average_time_of_no_times_is_none() {
    let none: [u32; 0] = [];
    assert_eq!(average_time(none.iter().copied()), None);
}

#[test]
fn average_time_takes_any_iterator_of_times() {
    let field = field();
    let times = finishers(&field).filter_map(|runner| runner.seconds);
    assert_eq!(average_time(times), Some(1992));
}
