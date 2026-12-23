mod common;

use common::{minutes, within_two_hours};
use l9_car_wash::{take_booking, Booking, Programme, Step};
use tokio::time::{sleep, Instant};

#[test]
fn each_programme_has_its_steps_and_price() {
    assert_eq!(
        Programme::Quick.steps(),
        vec![Step::Soak, Step::Rinse, Step::Dry]
    );
    assert_eq!(Programme::Standard.steps().len(), 5);
    assert_eq!(Programme::Works.steps().len(), 6);
    assert_eq!(Programme::Quick.price(), 400);
    assert_eq!(Programme::Works.price(), 1000);
}

#[tokio::test(start_paused = true)]
async fn a_booking_is_washed_on_a_task_of_its_own() {
    let handle = take_booking(Booking::new("YD71 KMB", Programme::Quick));
    let receipt = within_two_hours("the Quick wash", handle)
        .await
        .expect("the wash's task should finish");
    assert_eq!(receipt.plate, "YD71 KMB");
    assert_eq!(receipt.pence, 400);
    assert_eq!(receipt.steps, vec![Step::Soak, Step::Rinse, Step::Dry]);
}

#[tokio::test(start_paused = true)]
async fn a_wash_takes_its_steps_one_after_another() {
    let booked = Instant::now();
    let handle = take_booking(Booking::new("LS19 FJP", Programme::Works));
    let receipt = within_two_hours("the Works wash", handle)
        .await
        .expect("the wash's task should finish");
    assert_eq!(receipt.started, booked, "the wash should start at once");
    assert_eq!(
        receipt.finished - receipt.started,
        minutes(17),
        "the Works is 2 + 3 + 4 + 2 + 3 + 3 minutes"
    );
}

#[tokio::test(start_paused = true)]
async fn the_wash_runs_before_anyone_awaits_it() {
    let handle = take_booking(Booking::new("HX68 RRT", Programme::Quick));
    sleep(minutes(10)).await;
    assert!(
        handle.is_finished(),
        "a 7-minute wash booked 10 minutes ago should be done, awaited or not"
    );
}

#[tokio::test(start_paused = true)]
async fn bookings_taken_together_are_washed_side_by_side() {
    let opened = Instant::now();
    let works = take_booking(Booking::new("BD20 WXY", Programme::Works));
    let quick = take_booking(Booking::new("YA66 PLM", Programme::Quick));
    let standard = take_booking(Booking::new("HD17 ZZE", Programme::Standard));
    let (works, quick, standard) = within_two_hours("three washes", async {
        tokio::join!(works, quick, standard)
    })
    .await;
    let finished = |receipt: l9_car_wash::Receipt| receipt.finished - opened;
    assert_eq!(
        finished(quick.expect("the Quick task should finish")),
        minutes(7)
    );
    assert_eq!(
        finished(standard.expect("the Standard task should finish")),
        minutes(14)
    );
    assert_eq!(
        finished(works.expect("the Works task should finish")),
        minutes(17)
    );
    assert_eq!(
        opened.elapsed(),
        minutes(17),
        "each car has a bay of its own"
    );
}
