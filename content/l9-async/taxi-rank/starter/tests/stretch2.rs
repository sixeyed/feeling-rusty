mod common;

use common::{arrives_after, phone_line, secs, taxi, within_an_hour};
use l9_taxi_rank::stretch2::{dispatch, Booking, Job, Shift};
use l9_taxi_rank::Rank;
use tokio::time::{sleep, Instant};

fn booking(name: &str, pickup: &str) -> Booking {
    Booking {
        name: name.to_string(),
        pickup: pickup.to_string(),
    }
}

fn job(call_sign: &str, name: &str, pickup: &str) -> Job {
    Job {
        taxi: taxi(call_sign),
        booking: booking(name, pickup),
    }
}

#[tokio::test(start_paused = true)]
async fn each_taxi_goes_to_the_oldest_booking() {
    let rank = Rank::new();
    let line = phone_line(
        &[
            (0, "Ada"),
            (0, "Mill Lane"),
            (5, "Bea"),
            (5, "Station Road"),
        ],
        100,
    );
    arrives_after(&rank, secs(20), "Calder 7");
    arrives_after(&rank, secs(30), "Calder 9");

    let shift = within_an_hour("dispatch to finish the shift", dispatch(line, &rank)).await;

    assert_eq!(
        shift,
        Shift {
            jobs: vec![
                job("Calder 7", "Ada", "Mill Lane"),
                job("Calder 9", "Bea", "Station Road"),
            ],
            waiting: vec![],
        }
    );
}

#[tokio::test(start_paused = true)]
async fn a_taxi_arriving_in_the_middle_of_a_call_loses_nothing() {
    // Bea gives her name at 10 seconds and her pickup at 30. The taxi for
    // Ada comes in at 20, between the two.
    let rank = Rank::new();
    let line = phone_line(
        &[
            (0, "Ada"),
            (0, "Mill Lane"),
            (10, "Bea"),
            (30, "Station Road"),
        ],
        100,
    );
    arrives_after(&rank, secs(20), "Calder 7");

    let shift = within_an_hour("dispatch to finish the shift", dispatch(line, &rank)).await;

    assert_eq!(shift.jobs, vec![job("Calder 7", "Ada", "Mill Lane")]);
    assert_eq!(
        shift.waiting,
        vec![booking("Bea", "Station Road")],
        "Bea's booking was lost or garbled when the taxi came in during her call"
    );
}

#[tokio::test(start_paused = true)]
async fn a_taxi_goes_out_as_it_arrives_even_in_the_middle_of_a_call() {
    let rank = Rank::new();
    let line = phone_line(
        &[
            (0, "Ada"),
            (0, "Mill Lane"),
            (10, "Bea"),
            (30, "Station Road"),
        ],
        100,
    );
    arrives_after(&rank, secs(20), "Calder 7");

    let (shift, on_the_rank_at_25_seconds) = tokio::join!(
        within_an_hour("dispatch to finish the shift", dispatch(line, &rank)),
        async {
            sleep(secs(25)).await;
            rank.waiting()
        }
    );

    assert_eq!(
        on_the_rank_at_25_seconds,
        vec![],
        "the taxi that came in at 20 seconds should go to Ada straight away, not wait for Bea's call to end"
    );
    assert_eq!(shift.jobs, vec![job("Calder 7", "Ada", "Mill Lane")]);
}

#[tokio::test(start_paused = true)]
async fn a_call_split_by_a_taxi_keeps_its_name_and_pickup_together() {
    let rank = Rank::new();
    let line = phone_line(
        &[
            (0, "Ada"),
            (0, "Mill Lane"),
            (10, "Bea"),
            (30, "Station Road"),
            (40, "Cal"),
            (40, "Bank Street"),
        ],
        100,
    );
    arrives_after(&rank, secs(20), "Calder 7");
    arrives_after(&rank, secs(50), "Calder 9");

    let shift = within_an_hour("dispatch to finish the shift", dispatch(line, &rank)).await;

    assert_eq!(
        shift,
        Shift {
            jobs: vec![
                job("Calder 7", "Ada", "Mill Lane"),
                job("Calder 9", "Bea", "Station Road"),
            ],
            waiting: vec![booking("Cal", "Bank Street")],
        }
    );
}

#[tokio::test(start_paused = true)]
async fn a_taxi_waits_on_the_rank_until_someone_books() {
    let rank = Rank::new();
    arrives_after(&rank, secs(5), "Calder 7");
    let line = phone_line(&[(10, "Ada"), (10, "Mill Lane")], 100);

    let shift = within_an_hour("dispatch to finish the shift", dispatch(line, &rank)).await;

    assert_eq!(shift.jobs, vec![job("Calder 7", "Ada", "Mill Lane")]);
    assert!(rank.waiting().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_taxi_nobody_needs_stays_on_the_rank() {
    let rank = Rank::new();
    let line = phone_line(&[(0, "Ada"), (0, "Mill Lane")], 100);
    arrives_after(&rank, secs(20), "Calder 7");
    arrives_after(&rank, secs(30), "Calder 9");

    let shift = within_an_hour("dispatch to finish the shift", dispatch(line, &rank)).await;

    assert_eq!(shift.jobs, vec![job("Calder 7", "Ada", "Mill Lane")]);
    assert_eq!(rank.waiting(), vec![taxi("Calder 9")]);
}

#[tokio::test(start_paused = true)]
async fn the_shift_ends_when_the_line_closes() {
    let rank = Rank::new();
    let line = phone_line(
        &[
            (0, "Ada"),
            (0, "Mill Lane"),
            (5, "Bea"),
            (5, "Station Road"),
        ],
        100,
    );
    let start = Instant::now();

    let shift = within_an_hour("dispatch to finish the shift", dispatch(line, &rank)).await;

    assert_eq!(start.elapsed(), secs(100));
    assert_eq!(
        shift,
        Shift {
            jobs: vec![],
            waiting: vec![booking("Ada", "Mill Lane"), booking("Bea", "Station Road")],
        }
    );
}
