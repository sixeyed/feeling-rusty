mod common;

use std::collections::VecDeque;
use std::time::Duration;

use common::{depot, report, secs, within_an_hour};
use l9_bus_tracker::{spawn_tracker, track_feed, Board, Feed, Position};
use tokio::task::JoinHandle;
use tokio::time::{sleep, Instant};

/// A feed from a bus's radio: each report comes a set time after the one
/// before it, and the feed ends when the script runs out.
struct Radio {
    script: VecDeque<(Duration, Position)>,
}

impl Radio {
    fn new(script: &[(u64, Position)]) -> Radio {
        Radio {
            script: script
                .iter()
                .map(|(after, position)| (secs(*after), position.clone()))
                .collect(),
        }
    }
}

impl Feed for Radio {
    async fn next_position(&mut self) -> Option<Position> {
        let (after, position) = self.script.pop_front()?;
        sleep(after).await;
        Some(position)
    }
}

/// Tracks any feed at all on a task of its own. This only builds if every
/// feed's `next_position` promises a future that can be sent to a task.
fn on_a_task<F: Feed + Send + 'static>(feed: F) -> JoinHandle<Board> {
    tokio::spawn(track_feed(feed))
}

#[tokio::test(start_paused = true)]
async fn a_tracker_reads_a_feed_of_any_kind() {
    let radio = Radio::new(&[
        (10, report(7, "Market Place", (7, 0), 0)),
        (15, report(7, "Station Road", (7, 4), 1)),
    ]);
    let start = Instant::now();

    let board = within_an_hour("track_feed to finish", track_feed(radio)).await;

    assert_eq!(
        board.where_is(7),
        Some(&report(7, "Station Road", (7, 4), 1))
    );
    assert_eq!(board.reports(), 2);
    assert_eq!(start.elapsed(), secs(25));
}

#[tokio::test(start_paused = true)]
async fn a_depots_channel_is_a_feed() {
    let feed = depot(
        &[
            (10, report(7, "Market Place", (7, 0), 0)),
            (20, report(12, "Low Bridge", (7, 2), 1)),
        ],
        30,
    );
    let start = Instant::now();

    let board = within_an_hour("track_feed to finish", track_feed(feed)).await;

    assert_eq!(board.buses(), [7, 12]);
    assert_eq!(start.elapsed(), secs(30));
}

#[tokio::test(start_paused = true)]
async fn a_spawned_tracker_starts_at_once() {
    let feed = depot(&[(10, report(7, "Market Place", (7, 0), 0))], 30);

    let tracker = spawn_tracker(feed);
    sleep(secs(60)).await;

    assert!(
        tracker.is_finished(),
        "the tracker should have run on its own task without being awaited"
    );
    let board = tracker.await.expect("the tracker's task shouldn't fail");
    assert_eq!(board.buses(), [7]);
}

#[tokio::test(start_paused = true)]
async fn spawned_trackers_run_side_by_side() {
    let north = Radio::new(&[
        (10, report(7, "Market Place", (7, 0), 0)),
        (20, report(7, "Station Road", (7, 4), 1)),
    ]);
    let south = Radio::new(&[(30, report(31, "Ferry Lane", (7, 3), 2))]);
    let start = Instant::now();

    let north = spawn_tracker(north);
    let south = spawn_tracker(south);
    let north = within_an_hour("the north tracker", north).await.unwrap();
    let south = within_an_hour("the south tracker", south).await.unwrap();

    assert_eq!(north.buses(), [7]);
    assert_eq!(south.buses(), [31]);
    assert_eq!(start.elapsed(), secs(30));
}

#[tokio::test(start_paused = true)]
async fn any_feed_that_is_send_can_be_tracked_on_a_task() {
    let radio = Radio::new(&[(10, report(12, "Low Bridge", (7, 2), 1))]);
    let channel = depot(&[(20, report(31, "Ferry Lane", (7, 3), 2))], 30);

    let radio = within_an_hour("the radio's tracker", on_a_task(radio)).await;
    let channel = within_an_hour("the channel's tracker", on_a_task(channel)).await;

    assert_eq!(radio.unwrap().buses(), [12]);
    assert_eq!(channel.unwrap().buses(), [31]);
}
