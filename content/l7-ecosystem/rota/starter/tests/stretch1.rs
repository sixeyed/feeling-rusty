use chrono::{Days, NaiveDate};
use l7_rota::{is_weekend, monday_of, parse_day, rota_text, week_of_shifts};

fn day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("a real date")
}

#[test]
fn reads_a_date_written_year_month_day() {
    assert_eq!(parse_day("2026-12-14"), Ok(day(2026, 12, 14)));
    assert_eq!(parse_day("2028-02-29"), Ok(day(2028, 2, 29)));
}

#[test]
fn refuses_text_that_is_not_a_real_date_in_that_form() {
    for text in [
        "14/12/2026",
        "2026-02-29",
        "2026-13-01",
        "2026-12-14 Asha",
        "next Monday",
        "",
    ] {
        assert!(parse_day(text).is_err(), "{text:?} should not be a date");
    }
}

#[test]
fn finds_the_monday_on_or_before_a_day() {
    assert_eq!(monday_of(day(2026, 12, 14)), Some(day(2026, 12, 14)));
    assert_eq!(monday_of(day(2026, 12, 16)), Some(day(2026, 12, 14)));
    assert_eq!(monday_of(day(2026, 12, 20)), Some(day(2026, 12, 14)));
    assert_eq!(monday_of(day(2027, 1, 3)), Some(day(2026, 12, 28)));
}

#[test]
fn there_is_no_monday_before_the_first_date_there_is() {
    // NaiveDate::MIN is a Thursday; its Monday would be before it.
    assert_eq!(monday_of(NaiveDate::MIN), None);
    let first_monday = NaiveDate::MIN + Days::new(4);
    assert_eq!(monday_of(first_monday), Some(first_monday));
}

#[test]
fn saturday_and_sunday_are_the_weekend() {
    let week: Vec<bool> = (14..=20).map(|d| is_weekend(day(2026, 12, d))).collect();
    assert_eq!(week, [false, false, false, false, false, true, true]);
}

#[test]
fn writes_the_rota_one_shift_to_a_line() {
    let shifts = week_of_shifts(day(2026, 12, 14), &["Asha", "Ben", "Cara"]);
    assert_eq!(
        rota_text(&shifts),
        "2026-12-14 Asha\n\
         2026-12-15 Ben\n\
         2026-12-16 Cara\n\
         2026-12-17 Asha\n\
         2026-12-18 Ben\n\
         2026-12-19 Cara (weekend)\n\
         2026-12-20 Asha (weekend)\n"
    );
}

#[test]
fn the_rota_reads_back_with_parse_day() {
    let shifts = week_of_shifts(day(2027, 1, 3), &["Dev"]);
    let text = rota_text(&shifts);
    for (line, shift) in text.lines().zip(&shifts) {
        let (date, _) = line.split_once(' ').expect("a date, then a space");
        assert_eq!(parse_day(date), Ok(shift.date));
    }
    assert_eq!(text.lines().count(), 7);
}
