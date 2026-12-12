use chrono::NaiveDate;
use l7_rota::stretch3::{closed_notice, is_closed, CLOSED_DAYS};
use std::sync::LazyLock;

fn day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("a real date")
}

#[test]
fn closed_days_is_a_lazy_lock() {
    let days: &LazyLock<Vec<NaiveDate>> = &CLOSED_DAYS;
    assert_eq!(
        **days,
        vec![day(2026, 12, 25), day(2026, 12, 26), day(2027, 1, 1)]
    );
}

#[test]
fn knows_which_days_are_closed() {
    assert!(is_closed(day(2026, 12, 25)));
    assert!(is_closed(day(2027, 1, 1)));
    assert!(!is_closed(day(2026, 12, 24)));
    assert!(!is_closed(day(2027, 1, 2)));
}

#[test]
fn a_closed_day_has_a_notice_for_the_door() {
    assert_eq!(
        closed_notice(day(2026, 12, 25)),
        Some("Closed on Friday 25 December".to_string())
    );
    assert_eq!(
        closed_notice(day(2027, 1, 1)),
        Some("Closed on Friday 1 January".to_string())
    );
}

#[test]
fn every_closed_day_has_a_notice_in_the_same_form() {
    for &closed in CLOSED_DAYS.iter() {
        let expected = format!("Closed on {}", closed.format("%A %-d %B"));
        assert_eq!(closed_notice(closed), Some(expected));
    }
}

#[test]
fn an_open_day_has_no_notice() {
    assert_eq!(closed_notice(day(2026, 12, 24)), None);
    assert_eq!(closed_notice(day(2026, 12, 27)), None);
}
