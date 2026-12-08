use l4_hire_shop::{Drill, Hire, Ladder, Van};

/// A tool the shop added later. It only says its daily rate, so its quote
/// has to come from the trait.
struct Sander {
    rate: u32,
}

impl Hire for Sander {
    fn daily_rate(&self) -> u32 {
        self.rate
    }
}

/// Works for anything that can be hired, whatever its type.
fn rate_of<T: Hire>(item: &T) -> u32 {
    item.daily_rate()
}

#[test]
fn the_drill_from_core_is_9_pounds_a_day_or_14_for_a_hammer_drill() {
    assert_eq!(Drill { hammer: false }.daily_rate(), 9);
    assert_eq!(Drill { hammer: true }.daily_rate(), 14);
    assert_eq!(rate_of(&Drill { hammer: true }), 14);
}

#[test]
fn a_short_hire_is_the_daily_rate_times_the_days() {
    assert_eq!(Ladder { length_m: 4 }.quote(1), 12);
    assert_eq!(Ladder { length_m: 4 }.quote(3), 36);
    assert_eq!(Drill { hammer: false }.quote(6), 54);
}

#[test]
fn a_full_week_is_charged_as_five_days() {
    assert_eq!(Ladder { length_m: 4 }.quote(7), 60);
    assert_eq!(Drill { hammer: true }.quote(14), 140);
}

#[test]
fn days_past_a_full_week_are_charged_at_the_daily_rate() {
    assert_eq!(Drill { hammer: true }.quote(9), 98);
    assert_eq!(Ladder { length_m: 8 }.quote(16), 216);
}

#[test]
fn a_type_that_only_gives_its_daily_rate_still_gets_a_quote() {
    let sander = Sander { rate: 6 };
    assert_eq!(sander.quote(2), 12);
    assert_eq!(sander.quote(8), 36);
}

#[test]
fn a_van_is_priced_by_its_seats() {
    assert_eq!(Van { seats: 2 }.daily_rate(), 45);
    assert_eq!(Van { seats: 3 }.daily_rate(), 45);
    assert_eq!(Van { seats: 6 }.daily_rate(), 60);
}

#[test]
fn a_van_quote_is_every_day_plus_25_pounds_insurance_with_no_weekly_deal() {
    assert_eq!(Van { seats: 3 }.quote(1), 70);
    assert_eq!(Van { seats: 3 }.quote(2), 115);
    assert_eq!(Van { seats: 3 }.quote(7), 340);
    assert_eq!(Van { seats: 6 }.quote(10), 625);
}
