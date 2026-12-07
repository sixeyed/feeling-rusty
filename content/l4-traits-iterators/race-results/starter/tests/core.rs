mod common;

use common::field;
use l4_race_results::{club_runners, finishers, non_finishers, times_under, Runner};

#[test]
fn finishers_yields_the_runners_with_a_time() {
    let field = field();
    let bibs: Vec<u32> = finishers(&field).map(|runner| runner.bib).collect();
    assert_eq!(bibs, [101, 103, 104, 105, 107]);
}

#[test]
fn finishers_lets_the_caller_count_them_or_take_the_first() {
    let field = field();
    assert_eq!(finishers(&field).count(), 5);
    let first = finishers(&field).next();
    assert_eq!(first.map(|runner| runner.bib), Some(101));
    assert!(finishers(&[]).next().is_none());
}

#[test]
fn non_finishers_are_the_bibs_with_no_time() {
    assert_eq!(non_finishers(&field()), [102, 106]);
    assert_eq!(non_finishers(&field()[..1]), []);
}

#[test]
fn club_runners_copies_out_one_clubs_runners() {
    let field = field();
    let harriers: Vec<Runner> = club_runners(&field, "Riverside Harriers");
    assert_eq!(harriers.len(), 3);
    assert_eq!(harriers[0], field[0]);
    assert_eq!(harriers[2].name, "Gus Moreno");
    // The field still has everyone.
    assert_eq!(field.len(), 7);
}

#[test]
fn club_runners_of_a_club_with_nobody_running_is_empty() {
    assert!(club_runners(&field(), "Park Joggers").is_empty());
}

#[test]
fn times_under_keeps_the_times_strictly_inside_the_limit() {
    let times = [1865, 1702, 2210, 1702, 2484];
    assert_eq!(times_under(&times, 1800), [1702, 1702]);
    assert_eq!(times_under(&[1800, 1799], 1800), [1799]);
    assert_eq!(times_under(&times, 1000), []);
}
