//! The ledger: what each paid wash took, shared by every booking's task and
//! the cashing up at the end of the day.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::sleep;

use crate::{wash, Booking, Receipt};

/// How long the receipt printer takes over one receipt.
pub const PRINTING: Duration = Duration::from_secs(60);

/// How long it takes to send the day's figures to head office.
pub const SENDING: Duration = Duration::from_secs(5 * 60);

/// The day's takings so far.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Ledger {
    /// The plates of the cars paid for, in the order they were paid.
    pub paid: Vec<String>,
    /// The total paid, in pence.
    pub pence: u32,
}

/// The day's figures, as sent to head office.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayReport {
    pub cars: usize,
    pub pence: u32,
}

/// Washes the car on a task of its own; when it's done, the payment goes in
/// the ledger and the receipt is printed.
pub fn take_paid_booking(ledger: Arc<Mutex<Ledger>>, booking: Booking) -> JoinHandle<Receipt> {
    tokio::spawn(async move {
        let receipt = wash(booking).await;
        pay(&ledger, &receipt).await;
        receipt
    })
}

/// Puts the payment in the ledger and prints the receipt.
async fn pay(ledger: &Mutex<Ledger>, receipt: &Receipt) {
    {
        let mut book = ledger.lock().unwrap();
        book.pence += receipt.pence;
        book.paid.push(receipt.plate.clone());
    }
    print_receipt(receipt).await;
}

/// The receipt printer is slow.
async fn print_receipt(_receipt: &Receipt) {
    sleep(PRINTING).await;
}

/// Cashes up: takes the day's figures, starts a new ledger, and sends the
/// figures to head office.
pub async fn cash_up(ledger: &Mutex<Ledger>) -> DayReport {
    let report = {
        let mut book = ledger.lock().unwrap();
        let day = std::mem::take(&mut *book);
        DayReport {
            cars: day.paid.len(),
            pence: day.pence,
        }
    };
    send_to_head_office(&report).await;
    report
}

/// Head office's line is slow.
async fn send_to_head_office(_report: &DayReport) {
    sleep(SENDING).await;
}
