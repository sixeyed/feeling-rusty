use l8_energy_bill::{bill, Account, Clock, Tariff};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A clock that always gives the time it was made with, so a test chooses
/// when "now" is.
struct FixedClock(SystemTime);

impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        self.0
    }
}

const HOUR: u64 = 3_600;
const DAY: u64 = 86_400;

/// Midnight at the start of 1 March 2026, UTC, in seconds since the Unix epoch.
const MARCH_1: u64 = 1_772_323_200;

const TARIFF: Tariff = Tariff {
    unit_rate: 25,
    standing_charge: 51,
};

/// The time `seconds` after the Unix epoch.
fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

/// An account last billed at `seconds`, with 5,000 kWh on the meter then.
fn account_billed_at(seconds: u64) -> Account {
    Account {
        number: String::from("WE-10442"),
        last_billed: at(seconds),
        last_reading: 5_000,
    }
}

#[test]
fn the_bill_is_stamped_with_the_clocks_time() {
    let mut account = account_billed_at(MARCH_1 + 9 * HOUR);
    let now = at(MARCH_1 + 30 * DAY + 9 * HOUR);
    let bill = bill(&mut account, 5_412, &TARIFF, &FixedClock(now));
    assert_eq!(
        bill.issued, now,
        "the bill should be issued at the clock's time"
    );
    assert_eq!(
        account.last_billed, now,
        "the account's last bill should be this one"
    );
}

#[test]
fn a_bill_thirty_days_on_charges_thirty_days() {
    let mut account = account_billed_at(MARCH_1 + 9 * HOUR);
    let clock = FixedClock(at(MARCH_1 + 30 * DAY + 9 * HOUR));
    let bill = bill(&mut account, 5_412, &TARIFF, &clock);
    assert_eq!(
        bill.days, 30,
        "billed at 09:00 on 1 March, now 09:00 on 31 March"
    );
    assert_eq!(bill.units, 412);
    assert_eq!(bill.total(), 412 * 25 + 30 * 51);
}

#[test]
fn a_bill_run_at_midnight_counts_the_new_day() {
    let mut account = account_billed_at(MARCH_1 + 9 * HOUR);
    let clock = FixedClock(at(MARCH_1 + 30 * DAY));
    let bill = bill(&mut account, 5_412, &TARIFF, &clock);
    assert_eq!(
        bill.days, 30,
        "billed at 09:00 on 1 March, now 00:00 on 31 March: 2 to 31 March is 30 days"
    );
}

#[test]
fn a_bill_run_just_before_midnight_counts_that_day_only() {
    let mut account = account_billed_at(MARCH_1 + 9 * HOUR);
    let clock = FixedClock(at(MARCH_1 + 30 * DAY - 60));
    let bill = bill(&mut account, 5_412, &TARIFF, &clock);
    assert_eq!(
        bill.days, 29,
        "billed at 09:00 on 1 March, now 23:59 on 30 March: 2 to 30 March is 29 days"
    );
}

#[test]
fn a_second_bill_on_the_same_day_has_no_standing_charge() {
    let mut account = account_billed_at(MARCH_1 + 9 * HOUR);
    let clock = FixedClock(at(MARCH_1 + 17 * HOUR));
    let bill = bill(&mut account, 5_010, &TARIFF, &clock);
    assert_eq!(
        bill.days, 0,
        "billed at 09:00 on 1 March, now 17:00 the same day"
    );
    assert_eq!(bill.total(), 10 * 25);
}

#[test]
fn the_next_bill_carries_on_from_this_one() {
    let mut account = account_billed_at(MARCH_1 + 9 * HOUR);
    bill(
        &mut account,
        5_412,
        &TARIFF,
        &FixedClock(at(MARCH_1 + 30 * DAY)),
    );
    let clock = FixedClock(at(MARCH_1 + 60 * DAY + 9 * HOUR));
    let next = bill(&mut account, 5_600, &TARIFF, &clock);
    assert_eq!(
        next.days, 30,
        "billed at 00:00 on 31 March, now 09:00 on 30 April: 1 to 30 April is 30 days"
    );
    assert_eq!(
        next.units, 188,
        "5,600 kWh on the meter now, 5,412 last time"
    );
}
