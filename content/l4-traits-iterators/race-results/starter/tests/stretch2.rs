mod common;

use common::field;
use l4_race_results::stretch2::{club_count, names_by_bib, parse_times, results_sheet, BadTime};

#[test]
fn names_by_bib_looks_up_every_runner() {
    let field = field();
    let names = names_by_bib(&field);
    assert_eq!(names.len(), 7);
    assert_eq!(names[&103], "Cara Doyle");
    assert_eq!(names[&106], "Finn Walsh");
    assert_eq!(names.get(&999), None);
}

#[test]
fn club_count_counts_each_club_once() {
    let field = field();
    assert_eq!(club_count(&field), 3);
    assert_eq!(club_count(&field[..3]), 2);
    assert_eq!(club_count(&[]), 0);
}

#[test]
fn results_sheet_has_a_line_per_finisher() {
    let field = field();
    assert_eq!(
        results_sheet(&field),
        "101 Ana Lima 31:05\n\
         103 Cara Doyle 28:22\n\
         104 Dev Patel 36:50\n\
         105 Eve Marsh 28:22\n\
         107 Gus Moreno 41:24\n"
    );
    assert_eq!(results_sheet(&field[1..2]), "");
}

#[test]
fn parse_times_reads_every_entry() {
    assert_eq!(
        parse_times(&["1865", "1702", "2210"]),
        Ok(vec![1865, 1702, 2210])
    );
    assert_eq!(parse_times(&[]), Ok(vec![]));
}

#[test]
fn parse_times_stops_at_the_first_bad_entry() {
    assert_eq!(
        parse_times(&["1865", "19o4", "2210", "-5"]),
        Err(BadTime("19o4".to_string()))
    );
    assert_eq!(parse_times(&["", "1702"]), Err(BadTime(String::new())));
}
