//! Billing for Wainhouse Energy, a community energy co-op: what each
//! household owes, how it hears about its bill, and how it pays.

use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds in a day. Unix time counts every day as exactly this many.
const SECONDS_PER_DAY: u64 = 86_400;

/// How many times `send_bill` tries each notifier before giving up on it.
const ATTEMPTS: usize = 3;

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
    let now = clock.now();
    let days = day_number(now).saturating_sub(day_number(account.last_billed));
    let units = reading.saturating_sub(account.last_reading);
    account.last_billed = now;
    account.last_reading = reading;
    Bill {
        account: account.number.clone(),
        issued: now,
        days,
        units,
        tariff: *tariff,
    }
}

/// The day `time` falls on, counted in whole days since 1 January 1970, UTC.
fn day_number(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() / SECONDS_PER_DAY)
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

/// A way of telling a customer something.
pub trait Notifier {
    /// Delivers `text`, or says it couldn't.
    fn send(&self, text: &str) -> Result<(), NotSent>;
}

/// Tells a customer by email.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmailNotifier {
    /// The address to send to.
    pub address: String,
}

impl Notifier for EmailNotifier {
    fn send(&self, text: &str) -> Result<(), NotSent> {
        mail::send(&self.address, text)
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

/// Sends the bill's notice through each notifier, trying each up to three
/// times and stopping at the first success, and says how many delivered it.
pub fn send_bill(bill: &Bill, notifiers: &[&dyn Notifier]) -> usize {
    let text = notice(bill);
    notifiers
        .iter()
        .filter(|notifier| (0..ATTEMPTS).any(|_| notifier.send(&text).is_ok()))
        .count()
}

/// Shares `total` pence over `months` monthly payments that add up to it
/// exactly. They differ by a penny at most, and the first ones take any
/// pennies left over. No months gives no payments.
pub fn instalments(total: u64, months: u32) -> Vec<u64> {
    if months == 0 {
        return Vec::new();
    }
    let months = u64::from(months);
    let each = total / months;
    let left_over = total % months;
    (0..months)
        .map(|month| if month < left_over { each + 1 } else { each })
        .collect()
}

/// Writes an amount in pence as pounds, such as `£12.05`.
pub fn format_pounds(pence: u64) -> String {
    format!("£{}.{:02}", pence / 100, pence % 100)
}

/// Reads an amount written as `format_pounds` writes it: `£`, the pounds,
/// a point and exactly two digits of pence. Anything else is `None`.
pub fn parse_pounds(text: &str) -> Option<u64> {
    let (pounds, pence) = text.strip_prefix('£')?.split_once('.')?;
    if pounds.is_empty() || pence.len() != 2 || !all_digits(pounds) || !all_digits(pence) {
        return None;
    }
    let pounds: u64 = pounds.parse().ok()?;
    let pence: u64 = pence.parse().ok()?;
    pounds.checked_mul(100)?.checked_add(pence)
}

fn all_digits(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}

/// The bill as the customer reads it.
pub fn invoice(bill: &Bill) -> String {
    let energy = format!("Energy, {} kWh at {}p", bill.units, bill.tariff.unit_rate);
    let standing = format!(
        "Standing, {} days at {}p",
        bill.days, bill.tariff.standing_charge
    );
    format!(
        "Wainhouse Energy Co-op\nAccount {}\n\n{}{}{:>40}\n{}",
        bill.account,
        item(&energy, bill.energy()),
        item(&standing, bill.standing()),
        "-".repeat(10),
        item("Total", bill.total())
    )
}

/// One line of the invoice: what it's for on the left, and the amount
/// right-aligned so the line is 40 characters wide.
fn item(label: &str, pence: u64) -> String {
    format!("{label:<30}{:>10}\n", format_pounds(pence))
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
