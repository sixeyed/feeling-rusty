mod common;

use common::{report, secs, within_an_hour, Gauge};
use l9_bus_tracker::{with_routes, Position, Sighting};
use tokio::time::{sleep, Instant};
use tokio_stream::StreamExt;

/// A report from each bus in `buses`, in that order.
fn reports_from(buses: &[u32]) -> Vec<Position> {
    buses
        .iter()
        .map(|&bus| report(bus, "Market Place", (8, 0), 0))
        .collect()
}

/// The fleet numbers of `sightings`, in the order they came.
fn buses_in(sightings: &[Sighting]) -> Vec<u32> {
    sightings
        .iter()
        .map(|sighting| sighting.position.bus)
        .collect()
}

#[tokio::test(start_paused = true)]
async fn every_report_comes_back_with_its_buses_route() {
    let gauge = Gauge::default();
    let reports = reports_from(&[7, 12, 31]);

    let sightings = with_routes(tokio_stream::iter(reports.clone()), gauge.lookup(&[]), 2);
    let mut sightings: Vec<Sighting> =
        within_an_hour("every lookup to finish", sightings.collect()).await;

    sightings.sort_by_key(|sighting| sighting.position.bus);
    let expected: Vec<Sighting> = reports
        .into_iter()
        .map(|position| Sighting {
            route: format!("R{}", position.bus),
            position,
        })
        .collect();
    assert_eq!(sightings, expected);
    assert_eq!(gauge.started(), 3, "each bus should be looked up once");
}

#[tokio::test(start_paused = true)]
async fn no_more_than_the_limit_are_looked_up_at_once() {
    let gauge = Gauge::default();
    let reports = reports_from(&[1, 2, 3, 4, 5, 6, 7]);
    let start = Instant::now();

    let sightings = with_routes(tokio_stream::iter(reports), gauge.lookup(&[]), 3);
    let sightings: Vec<Sighting> =
        within_an_hour("every lookup to finish", sightings.collect()).await;

    assert_eq!(sightings.len(), 7);
    assert_eq!(
        gauge.most_at_once(),
        3,
        "with a limit of 3, three lookups should run at once, and never more"
    );
    assert_eq!(
        start.elapsed(),
        secs(30),
        "seven 10-second lookups, three at a time, should take 30 seconds"
    );
}

#[tokio::test(start_paused = true)]
async fn routes_come_back_in_the_order_their_lookups_finish() {
    let gauge = Gauge::default();
    let reports = reports_from(&[7, 12, 31]);
    let lookup = gauge.lookup(&[(7, 30), (12, 20), (31, 10)]);

    let sightings = with_routes(tokio_stream::iter(reports), lookup, 3);
    let sightings: Vec<Sighting> =
        within_an_hour("every lookup to finish", sightings.collect()).await;

    assert_eq!(
        buses_in(&sightings),
        [31, 12, 7],
        "the quickest lookup should come back first, whatever order the reports came in"
    );
}

#[tokio::test(start_paused = true)]
async fn a_slow_lookup_holds_up_one_place_not_the_rest() {
    let gauge = Gauge::default();
    let reports = reports_from(&[7, 12, 31, 40]);
    let lookup = gauge.lookup(&[(7, 30), (12, 10), (31, 10), (40, 5)]);
    let start = Instant::now();

    let sightings = with_routes(tokio_stream::iter(reports), lookup, 2);
    let sightings: Vec<Sighting> =
        within_an_hour("every lookup to finish", sightings.collect()).await;

    assert_eq!(buses_in(&sightings), [12, 31, 40, 7]);
    assert_eq!(
        start.elapsed(),
        secs(30),
        "while bus 7's 30-second lookup runs, the other place should get through the rest"
    );
}

#[tokio::test(start_paused = true)]
async fn lookups_only_start_as_the_sightings_are_read() {
    let gauge = Gauge::default();
    let reports = reports_from(&[1, 2, 3, 4, 5, 6]);

    let mut sightings = with_routes(tokio_stream::iter(reports), gauge.lookup(&[]), 2);
    sleep(secs(60)).await;
    assert_eq!(
        gauge.started(),
        0,
        "nothing should be looked up until the sightings are read"
    );

    let first = within_an_hour("the first sighting", sightings.next()).await;
    assert!(first.is_some());
    drop(sightings);
    sleep(secs(60)).await;

    assert!(
        gauge.started() <= 3,
        "reading one sighting with a limit of 2 started {} lookups, when it needs no more than 3",
        gauge.started()
    );
}
