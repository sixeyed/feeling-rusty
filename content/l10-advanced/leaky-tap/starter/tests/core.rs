use l10_leaky_tap::day::Day;

/// A day with a dripping tap: at least a litre every hour of the night,
/// a shower at 7am and the washing machine at 6pm.
fn dripping_day() -> Day {
    Day::new([
        2, 1, 1, 3, 1, 4, 12, 95, 20, 6, 3, 8, 15, 4, 2, 6, 9, 22, 60, 14, 7, 5, 3, 2,
    ])
}

#[test]
fn reads_each_hour_of_the_day() {
    let day = dripping_day();
    assert_eq!(day.litres(0), Some(2));
    assert_eq!(day.litres(7), Some(95));
    assert_eq!(day.litres(23), Some(2));
}

#[test]
fn an_hour_past_the_end_of_the_day_is_none() {
    let day = dripping_day();
    assert_eq!(day.litres(24), None, "a day has hours 0 to 23");
}

#[test]
fn a_dripping_tap_shows_at_night() {
    let day = dripping_day();
    assert_eq!(day.night_flow(), 1);
    assert!(day.dripping());
}

#[test]
fn an_hour_with_no_water_at_night_means_no_drip() {
    let mut litres = [5; 24];
    litres[3] = 0;
    let day = Day::new(litres);
    assert_eq!(day.night_flow(), 0);
    assert!(!day.dripping());
}
