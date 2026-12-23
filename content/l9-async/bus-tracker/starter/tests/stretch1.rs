mod common;

use common::{depot, open_depot, report, secs, within_an_hour};
use l9_bus_tracker::{clock, late_buses, Late};
use tokio::sync::mpsc;
use tokio::time::{sleep, Instant};
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;

fn late(bus: u32, stop: &str, minutes: u32) -> Late {
    Late {
        bus,
        stop: stop.to_string(),
        minutes,
    }
}

#[tokio::test(start_paused = true)]
async fn only_buses_late_by_the_threshold_or_more_are_reported() {
    let north = tokio_stream::iter(vec![
        report(7, "Market Place", (17, 0), 0),
        report(12, "Low Bridge", (17, 2), 4),
        report(14, "Mill Lane", (17, 3), 5),
        report(7, "Station Road", (17, 5), 9),
    ]);

    let alerts = late_buses(north, tokio_stream::empty(), 5, clock(18, 0));
    let alerts: Vec<Late> = within_an_hour("the alerts to end", alerts.collect()).await;

    assert_eq!(
        alerts,
        [late(14, "Mill Lane", 5), late(7, "Station Road", 9)]
    );
}

#[tokio::test(start_paused = true)]
async fn both_depots_feeds_are_merged_as_their_reports_arrive() {
    let north = depot(
        &[
            (10, report(7, "Market Place", (17, 0), 6)),
            (30, report(7, "Station Road", (17, 5), 8)),
        ],
        40,
    );
    let south = depot(&[(20, report(31, "Ferry Lane", (17, 3), 12))], 40);
    let start = Instant::now();

    let alerts = late_buses(
        ReceiverStream::new(north),
        ReceiverStream::new(south),
        5,
        clock(18, 0),
    );
    let alerts: Vec<Late> = within_an_hour("both depots to close", alerts.collect()).await;

    assert_eq!(
        alerts,
        [
            late(7, "Market Place", 6),
            late(31, "Ferry Lane", 12),
            late(7, "Station Road", 8),
        ]
    );
    assert_eq!(
        start.elapsed(),
        secs(40),
        "the alerts should end when both depots have closed"
    );
}

#[tokio::test(start_paused = true)]
async fn the_alerts_end_at_the_first_report_after_the_shift_while_the_feeds_stay_open() {
    let north = open_depot(&[
        (10, report(7, "Market Place", (17, 50), 6)),
        (20, report(12, "Low Bridge", (18, 0), 0)),
        (30, report(7, "Station Road", (18, 4), 9)),
    ]);
    let south = open_depot(&[]);
    let start = Instant::now();

    let alerts = late_buses(
        ReceiverStream::new(north),
        ReceiverStream::new(south),
        5,
        clock(18, 0),
    );
    let alerts: Vec<Late> = within_an_hour("the alerts to end at 18:00", alerts.collect()).await;

    assert_eq!(alerts, [late(7, "Market Place", 6)]);
    assert_eq!(
        start.elapsed(),
        secs(20),
        "the alerts should end with the first report at or after 18:00, on time or not"
    );
}

#[tokio::test(start_paused = true)]
async fn a_report_after_the_shift_from_either_depot_ends_the_alerts() {
    let north = open_depot(&[(20, report(12, "Low Bridge", (18, 1), 0))]);
    let south = open_depot(&[(30, report(31, "Ferry Lane", (17, 59), 15))]);
    let start = Instant::now();

    let alerts = late_buses(
        ReceiverStream::new(north),
        ReceiverStream::new(south),
        5,
        clock(18, 0),
    );
    let alerts: Vec<Late> = within_an_hour("the alerts to end at 18:00", alerts.collect()).await;

    assert_eq!(
        alerts,
        [],
        "the north depot's 18:01 report should end the alerts for both depots"
    );
    assert_eq!(start.elapsed(), secs(20));
}

#[tokio::test(start_paused = true)]
async fn nothing_is_read_from_the_feeds_until_the_alerts_are_read() {
    let (north_sender, north) = mpsc::channel(8);
    let (south_sender, south) = mpsc::channel(8);
    north_sender
        .send(report(7, "Market Place", (17, 0), 6))
        .await
        .unwrap();
    south_sender
        .send(report(31, "Ferry Lane", (17, 3), 12))
        .await
        .unwrap();

    let mut alerts = late_buses(
        ReceiverStream::new(north),
        ReceiverStream::new(south),
        5,
        clock(18, 0),
    );
    sleep(secs(60)).await;

    assert_eq!(
        (north_sender.capacity(), south_sender.capacity()),
        (7, 7),
        "late_buses shouldn't take anything from the feeds until its alerts are read"
    );
    let first = within_an_hour("the first alert", alerts.next()).await;
    assert!(
        first.is_some(),
        "the first alert should come once it's read"
    );
}
