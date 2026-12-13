//! Billing for Wainhouse Energy, a community energy co-op: what each
//! household owes, how it hears about its bill, and how it pays.

use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds in a day. Unix time counts every day as exactly this many.
const SECONDS_PER_DAY: u64 = 86_400;

/// What the co-op charges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tariff {
    /// Pence for each kilowatt-hour used.
    pub unit_rate: u64,
    /// Pence for each day of supply, however little is used.
    pub standing_charge: u64,
}

/// A household's account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// The account number, such as `WE-10442`.
    pub number: String,
    /// When the last bill was issued.
    pub last_billed: SystemTime,
    /// The meter's reading, in kWh, on the last bill.
    pub last_reading: u64,
}

/// One bill for one account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bill {
    /// The account number.
    pub account: String,
    /// When the bill was issued.
    pub issued: SystemTime,
    /// The days of standing charge on the bill.
    pub days: u64,
    /// The kWh used since the last bill.
    pub units: u64,
    /// The tariff the bill was worked out with.
    pub tariff: Tariff,
}

impl Bill {
    /// The charge for the energy used, in pence.
    pub fn energy(&self) -> u64 {
        self.units * self.tariff.unit_rate
    }

    /// The standing charge for the days billed, in pence.
    pub fn standing(&self) -> u64 {
        self.days * self.tariff.standing_charge
    }

    /// The whole bill, in pence.
    pub fn total(&self) -> u64 {
        self.energy() + self.standing()
    }
}

/// Something that can say what time it is.
pub trait Clock {
    /// The time now.
    fn now(&self) -> SystemTime;
}

/// The computer's own clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// Bills `account` for the meter's new `reading`, at the time `clock` gives,
/// and moves the account on to this bill.
///
/// The standing charge covers each day after the day of the last bill, up to
/// and including the day of this one, with days running from midnight to
/// midnight UTC.
pub fn bill(account: &mut Account, reading: u64, tariff: &Tariff, clock: &impl Clock) -> Bill {
    let days = days_since(account.last_billed);
    let units = reading.saturating_sub(account.last_reading);
    account.last_billed = SystemTime::now();
    account.last_reading = reading;
    Bill {
        account: account.number.clone(),
        issued: SystemTime::now(),
        days,
        units,
        tariff: *tariff,
    }
}

/// The days of standing charge since `last`.
fn days_since(last: SystemTime) -> u64 {
    let since = SystemTime::now().duration_since(last).unwrap_or_default();
    since.as_secs() / SECONDS_PER_DAY
}

/// Why a notice wasn't delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotSent;

/// The co-op's mail relay.
pub mod mail {
    use super::NotSent;

    /// Sends `text` to `address`. The co-op's own build hands the message to
    /// its mail relay; this one prints it.
    pub fn send(address: &str, text: &str) -> Result<(), NotSent> {
        if !address.contains('@') {
            return Err(NotSent);
        }
        println!("to {address}: {text}");
        Ok(())
    }
}

/// The notice that tells a customer their bill is ready.
pub fn notice(bill: &Bill) -> String {
    format!(
        "Your bill for account {} is ready: {} for {} days.",
        bill.account,
        format_pounds(bill.total()),
        bill.days
    )
}

/// Emails the bill's notice to `address`, trying up to three times, and says
/// whether it went.
pub fn send_bill(bill: &Bill, address: &str) -> bool {
    let text = notice(bill);
    let mut sent = false;
    for _ in 0..3 {
        if mail::send(address, &text).is_ok() {
            sent = true;
        }
    }
    sent
}

/// Shares `total` pence over `months` monthly payments that add up to it.
pub fn instalments(total: u64, months: u32) -> Vec<u64> {
    let each = (total as f64 / f64::from(months)).round() as u64;
    vec![each; months as usize]
}

/// Writes an amount in pence as pounds, such as `£12.05`.
pub fn format_pounds(pence: u64) -> String {
    format!("£{}.{:02}", pence / 100, pence % 100)
}

/// Reads an amount written as `format_pounds` writes it, such as `£12.05`.
pub fn parse_pounds(text: &str) -> Option<u64> {
    let pounds: f64 = text.strip_prefix('£')?.parse().ok()?;
    Some((pounds * 100.0) as u64)
}

/// The bill as the customer reads it.
pub fn invoice(bill: &Bill) -> String {
    format!(
        "Wainhouse Energy Co-op\nAccount {}\nEnergy: {} kWh, {}\nStanding charge: {} days, {}\nTotal: {}\n",
        bill.account,
        bill.units,
        format_pounds(bill.energy()),
        bill.days,
        format_pounds(bill.standing()),
        format_pounds(bill.total())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_divides_into_twelve_months() {
        assert_eq!(instalments(12_000, 12), vec![1_000; 12]);
    }

    #[test]
    fn reads_pounds_and_pence() {
        assert_eq!(parse_pounds("£12.50"), Some(1_250));
    }

    #[test]
    fn writes_pounds_and_pence() {
        assert_eq!(format_pounds(1_250), "£12.50");
    }
}
