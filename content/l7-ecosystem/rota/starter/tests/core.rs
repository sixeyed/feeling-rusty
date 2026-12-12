use chrono::NaiveDate;
use l7_rota::{week_of_shifts, Shift};

fn day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("a real date")
}

fn shift(date: NaiveDate, person: &str) -> Shift {
    Shift {
        date,
        person: person.to_string(),
    }
}

#[test]
fn a_week_is_seven_days_in_a_row() {
    let shifts = week_of_shifts(day(2026, 12, 14), &["Asha"]);
    let dates: Vec<NaiveDate> = shifts.iter().map(|s| s.date).collect();
    let expected: Vec<NaiveDate> = (14..=20).map(|d| day(2026, 12, d)).collect();
    assert_eq!(dates, expected);
}

#[test]
fn the_staff_take_the_days_in_turn() {
    let shifts = week_of_shifts(day(2026, 12, 14), &["Asha", "Ben", "Cara"]);
    assert_eq!(
        shifts,
        vec![
            shift(day(2026, 12, 14), "Asha"),
            shift(day(2026, 12, 15), "Ben"),
            shift(day(2026, 12, 16), "Cara"),
            shift(day(2026, 12, 17), "Asha"),
            shift(day(2026, 12, 18), "Ben"),
            shift(day(2026, 12, 19), "Cara"),
            shift(day(2026, 12, 20), "Asha"),
        ]
    );
}

#[test]
fn a_week_can_run_into_the_next_year() {
    let shifts = week_of_shifts(day(2026, 12, 28), &["Asha", "Ben"]);
    let dates: Vec<NaiveDate> = shifts.iter().map(|s| s.date).collect();
    assert_eq!(
        dates,
        vec![
            day(2026, 12, 28),
            day(2026, 12, 29),
            day(2026, 12, 30),
            day(2026, 12, 31),
            day(2027, 1, 1),
            day(2027, 1, 2),
            day(2027, 1, 3),
        ]
    );
}

#[test]
fn a_leap_year_week_has_the_29th_of_february() {
    let shifts = week_of_shifts(day(2028, 2, 26), &["Dev"]);
    let dates: Vec<NaiveDate> = shifts.iter().map(|s| s.date).collect();
    assert_eq!(
        dates,
        vec![
            day(2028, 2, 26),
            day(2028, 2, 27),
            day(2028, 2, 28),
            day(2028, 2, 29),
            day(2028, 3, 1),
            day(2028, 3, 2),
            day(2028, 3, 3),
        ]
    );
}

#[test]
fn with_more_staff_than_days_the_last_have_the_week_off() {
    let staff = [
        "Asha", "Ben", "Cara", "Dev", "Ellie", "Femi", "Gus", "Hana", "Ivo",
    ];
    let shifts = week_of_shifts(day(2026, 12, 14), &staff);
    let people: Vec<&str> = shifts.iter().map(|s| s.person.as_str()).collect();
    assert_eq!(people, staff[..7]);
}

#[test]
fn no_staff_means_no_shifts() {
    assert_eq!(week_of_shifts(day(2026, 12, 14), &[]), Vec::new());
}
