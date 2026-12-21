mod common;

use std::sync::{Arc, Mutex};

use common::{minutes, seconds, within_two_hours};
use l9_car_wash::stretch1::{cash_up, take_paid_booking, DayReport, Ledger};
use l9_car_wash::{Booking, Programme};
use tokio::time::{sleep, Instant};

fn new_ledger() -> Arc<Mutex<Ledger>> {
    Arc::new(Mutex::new(Ledger::default()))
}

#[tokio::test(start_paused = true)]
async fn a_paid_wash_goes_in_the_ledger() {
    let ledger = new_ledger();
    let handle = take_paid_booking(
        Arc::clone(&ledger),
        Booking::new("YD71 KMB", Programme::Standard),
    );
    let receipt = within_two_hours("a paid Standard wash", handle)
        .await
        .expect("the booking's task should finish");
    assert_eq!(receipt.pence, 700);
    let book = ledger.lock().unwrap();
    assert_eq!(book.paid, vec!["YD71 KMB".to_string()]);
    assert_eq!(book.pence, 700);
}

#[tokio::test(start_paused = true)]
async fn the_booking_ends_when_its_receipt_is_printed() {
    let opened = Instant::now();
    let handle = take_paid_booking(new_ledger(), Booking::new("LS19 FJP", Programme::Quick));
    within_two_hours("a paid Quick wash", handle)
        .await
        .expect("the booking's task should finish");
    assert_eq!(
        opened.elapsed(),
        minutes(8),
        "a 7-minute wash and a minute at the printer"
    );
}

#[tokio::test(start_paused = true)]
async fn the_ledger_is_free_while_a_receipt_prints() {
    let ledger = new_ledger();
    let handle = take_paid_booking(
        Arc::clone(&ledger),
        Booking::new("HX68 RRT", Programme::Quick),
    );
    // The wash ends at 7 minutes, and the receipt prints until 8.
    sleep(minutes(7) + seconds(30)).await;
    match ledger.try_lock() {
        Ok(book) => assert_eq!(book.pence, 400, "the wash should be paid for by now"),
        Err(_) => panic!("the ledger was still locked while the receipt printed"),
    }
    within_two_hours("a paid Quick wash", handle)
        .await
        .expect("the booking's task should finish");
}

#[tokio::test(start_paused = true)]
async fn cashing_up_reports_the_day_and_starts_a_new_ledger() {
    let ledger = new_ledger();
    let quick = take_paid_booking(
        Arc::clone(&ledger),
        Booking::new("BD20 WXY", Programme::Quick),
    );
    let works = take_paid_booking(
        Arc::clone(&ledger),
        Booking::new("YA66 PLM", Programme::Works),
    );
    let (quick, works) =
        within_two_hours("two paid washes", async { tokio::join!(quick, works) }).await;
    quick.expect("the Quick booking's task should finish");
    works.expect("the Works booking's task should finish");

    let report = within_two_hours("cashing up", cash_up(&ledger)).await;
    assert_eq!(
        report,
        DayReport {
            cars: 2,
            pence: 1400
        }
    );
    assert_eq!(*ledger.lock().unwrap(), Ledger::default());
}

#[tokio::test(start_paused = true)]
async fn the_ledger_is_free_while_the_figures_go_to_head_office() {
    let ledger = new_ledger();
    ledger.lock().unwrap().pence = 2100;
    let peek = async {
        sleep(minutes(2)).await;
        match ledger.try_lock() {
            Ok(book) => assert_eq!(book.pence, 0, "cashing up should start a new ledger"),
            Err(_) => panic!("the ledger was still locked while the figures went to head office"),
        }
    };
    let (report, ()) =
        within_two_hours("cashing up", async { tokio::join!(cash_up(&ledger), peek) }).await;
    assert_eq!(report.pence, 2100);
}
