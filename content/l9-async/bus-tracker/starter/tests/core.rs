mod common;

use common::{depot, open_depot, report, secs, within_an_hour};
use l9_bus_tracker::{first_sighting, positions, track};
use tokio::time::Instant;
use tokio_stream::StreamExt;

#[tokio::test(start_paused = true)]
async fn tracking_a_stream_keeps_each_buses_latest_position() {
    let day = tokio_stream::iter(vec![
        report(7, "Market Place", (7, 0), 0),
        report(12, "Low Bridge", (7, 2), 1),
        report(7, "Station Road", (7, 5), 2),
    ]);

    let board = within_an_hour("track to finish", track(day)).await;

    assert_eq!(board.buses(), [7, 12]);
    assert_eq!(
        board.where_is(7),
        Some(&report(7, "Station Road", (7, 5), 2))
    );
    assert_eq!(
        board.where_is(12),
        Some(&report(12, "Low Bridge", (7, 2), 1))
    );
    assert_eq!(board.reports(), 3);
}

#[tokio::test(start_paused = true)]
async fn an_empty_stream_gives_an_empty_board() {
    let board = within_an_hour("track to finish", track(tokio_stream::empty())).await;

    assert!(board.buses().is_empty());
    assert_eq!(board.reports(), 0);
}

#[tokio::test(start_paused = true)]
async fn positions_hands_each_report_on_as_it_arrives() {
    let mut feed = positions(depot(
        &[
            (10, report(7, "Market Place", (7, 0), 0)),
            (25, report(12, "Low Bridge", (7, 2), 1)),
        ],
        40,
    ));
    let start = Instant::now();

    let first = within_an_hour("the first report", feed.next()).await;
    assert_eq!(first, Some(report(7, "Market Place", (7, 0), 0)));
    assert_eq!(start.elapsed(), secs(10));

    let second = within_an_hour("the second report", feed.next()).await;
    assert_eq!(second, Some(report(12, "Low Bridge", (7, 2), 1)));
    assert_eq!(start.elapsed(), secs(25));

    let end = within_an_hour("the feed to close", feed.next()).await;
    assert_eq!(end, None, "the stream should end when the depot closes");
    assert_eq!(start.elapsed(), secs(40));
}

#[tokio::test(start_paused = true)]
async fn tracking_a_depots_feed_finishes_when_the_depot_closes_it() {
    let feed = positions(depot(
        &[
            (10, report(7, "Market Place", (7, 0), 0)),
            (20, report(12, "Low Bridge", (7, 2), 1)),
            (30, report(7, "Station Road", (7, 5), 2)),
        ],
        50,
    ));
    let start = Instant::now();

    let board = within_an_hour("track to finish when the depot closes", track(feed)).await;

    assert_eq!(start.elapsed(), secs(50));
    assert_eq!(board.buses(), [7, 12]);
    assert_eq!(board.reports(), 3);
}

#[tokio::test(start_paused = true)]
async fn first_sighting_stops_reading_as_soon_as_the_bus_reports() {
    let mut feed = positions(open_depot(&[
        (10, report(12, "Low Bridge", (7, 2), 1)),
        (20, report(7, "Market Place", (7, 5), 0)),
        (30, report(7, "Station Road", (7, 9), 1)),
    ]));
    let start = Instant::now();

    let seen = within_an_hour("bus 7 to report", first_sighting(&mut feed, 7)).await;

    assert_eq!(seen, Some(report(7, "Market Place", (7, 5), 0)));
    assert_eq!(start.elapsed(), secs(20));
    let next = within_an_hour("the report after bus 7's", feed.next()).await;
    assert_eq!(
        next,
        Some(report(7, "Station Road", (7, 9), 1)),
        "first_sighting shouldn't read past the report it was looking for"
    );
}

#[tokio::test(start_paused = true)]
async fn first_sighting_is_none_when_the_feed_closes_without_the_bus() {
    let feed = positions(depot(&[(10, report(12, "Low Bridge", (7, 2), 1))], 30));
    let start = Instant::now();

    let seen = within_an_hour("first_sighting to give up", first_sighting(feed, 7)).await;

    assert_eq!(seen, None);
    assert_eq!(start.elapsed(), secs(30));
}
