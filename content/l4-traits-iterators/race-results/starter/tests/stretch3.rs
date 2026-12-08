mod common;

use common::field;
use l4_race_results::stretch3::{adjust_times, confirmed_bibs, finisher_names, free_bibs};

#[test]
fn confirmed_bibs_are_the_first_runners_confirmed() {
    let field = field();
    let bibs = confirmed_bibs(&field, 2, |runner| runner.seconds.is_some());
    assert_eq!(bibs, [101, 103]);
    let harriers = confirmed_bibs(&field, 5, |runner| runner.club == "Riverside Harriers");
    assert_eq!(harriers, [101, 103, 107]);
}

#[test]
fn confirmed_bibs_checks_no_more_runners_than_it_needs() {
    let field = field();
    let mut checks = 0;
    let bibs = confirmed_bibs(&field, 2, |runner| {
        checks += 1;
        runner.seconds.is_some()
    });
    assert_eq!(bibs, [101, 103]);
    // 101 yes, 102 no, 103 yes: two found after three checks, so stop.
    assert_eq!(checks, 3);
}

#[test]
fn confirmed_bibs_of_none_checks_nobody() {
    let field = field();
    let mut checks = 0;
    let bibs = confirmed_bibs(&field, 0, |_| {
        checks += 1;
        true
    });
    assert!(bibs.is_empty());
    assert_eq!(checks, 0);
}

#[test]
fn free_bibs_skips_the_numbers_already_taken() {
    let field = field();
    assert_eq!(free_bibs(&field, 100, 3), [100, 108, 109]);
    assert_eq!(free_bibs(&field, 1, 2), [1, 2]);
    assert_eq!(free_bibs(&field, 103, 1), [108]);
}

#[test]
fn adjust_times_changes_every_finishing_time_in_place() {
    let mut field = field();
    adjust_times(&mut field, 7);
    assert_eq!(field[0].seconds, Some(1872));
    assert_eq!(field[6].seconds, Some(2491));
    // No time stays no time.
    assert_eq!(field[1].seconds, None);
}

#[test]
fn finisher_names_moves_the_names_out_of_the_field() {
    let names: Vec<String> = finisher_names(field());
    assert_eq!(
        names,
        [
            "Ana Lima",
            "Cara Doyle",
            "Dev Patel",
            "Eve Marsh",
            "Gus Moreno"
        ]
    );
}
