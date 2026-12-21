mod common;

use common::{minutes, within_two_hours};
use l9_car_wash::stretch3::{CarWash, Finished};
use l9_car_wash::{Booking, Programme, Receipt};
use tokio::task::JoinHandle;
use tokio::time::{sleep, Instant};

/// Books the car in on a task of its own, as the forecourt's tablet does.
fn book_in(car_wash: &CarWash, plate: &str, programme: Programme) -> JoinHandle<(u32, Receipt)> {
    let car_wash = car_wash.clone();
    let booking = Booking::new(plate, programme);
    tokio::spawn(async move { car_wash.wash(booking).await })
}

#[tokio::test(start_paused = true)]
async fn one_car_gets_a_ticket_and_a_receipt() {
    let car_wash = CarWash::new();
    let (ticket, receipt) = within_two_hours(
        "one Quick wash",
        book_in(&car_wash, "YD71 KMB", Programme::Quick),
    )
    .await
    .expect("the booking's task should finish");
    assert_eq!(ticket, 1);
    assert_eq!(receipt.plate, "YD71 KMB");
    assert_eq!(car_wash.takings().await, 400);
    assert_eq!(
        car_wash.finished().await,
        vec![Finished {
            ticket: 1,
            plate: "YD71 KMB".to_string()
        }]
    );
}

#[tokio::test(start_paused = true)]
async fn a_second_car_is_washed_while_the_first_is_still_in() {
    let opened = Instant::now();
    let car_wash = CarWash::new();
    let works = book_in(&car_wash, "LS19 FJP", Programme::Works);
    sleep(minutes(1)).await;
    let quick = book_in(&car_wash, "HX68 RRT", Programme::Quick);

    let (ticket, receipt) = within_two_hours("the second car", quick)
        .await
        .expect("the second booking's task should finish");
    assert_eq!(ticket, 2);
    assert_eq!(
        receipt.finished - opened,
        minutes(8),
        "the second car came in at 1 minute and its wash takes 7, so it shouldn't wait for the first"
    );
    assert!(
        !works.is_finished(),
        "the first car's 17-minute wash should still be going"
    );
    within_two_hours("the first car", works)
        .await
        .expect("the first booking's task should finish");
}

#[tokio::test(start_paused = true)]
async fn the_yard_can_be_read_while_a_car_is_in_the_wash() {
    let car_wash = CarWash::new();
    let works = book_in(&car_wash, "BD20 WXY", Programme::Works);
    sleep(minutes(5)).await;
    let in_the_wash = match tokio::time::timeout(minutes(1), car_wash.in_the_wash()).await {
        Ok(plates) => plates,
        Err(_) => panic!("looking at the yard waited for the car in the wash to finish"),
    };
    assert_eq!(
        in_the_wash,
        vec!["BD20 WXY".to_string()],
        "at 5 minutes the car should be in the wash"
    );
    within_two_hours("the Works wash", works)
        .await
        .expect("the booking's task should finish");
    assert!(car_wash.in_the_wash().await.is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_car_is_recorded_as_finished_and_paid_when_its_wash_ends() {
    let car_wash = CarWash::new();
    let works = book_in(&car_wash, "YA66 PLM", Programme::Works);
    let quick = book_in(&car_wash, "HD17 ZZE", Programme::Quick);
    sleep(minutes(10)).await;
    let takings = match tokio::time::timeout(minutes(1), car_wash.takings()).await {
        Ok(pence) => pence,
        Err(_) => panic!("reading the takings waited for the car in the wash to finish"),
    };
    assert_eq!(
        takings, 400,
        "at 10 minutes only the Quick wash is done and paid for"
    );
    let finished = car_wash.finished().await;
    assert_eq!(
        finished.len(),
        1,
        "at 10 minutes only the Quick wash is done"
    );
    assert_eq!(finished[0].plate, "HD17 ZZE");

    let (works, quick) =
        within_two_hours("both washes", async { tokio::join!(works, quick) }).await;
    works.expect("the Works booking's task should finish");
    quick.expect("the Quick booking's task should finish");
    assert_eq!(car_wash.takings().await, 1400);
    let plates: Vec<String> = car_wash
        .finished()
        .await
        .into_iter()
        .map(|f| f.plate)
        .collect();
    assert_eq!(plates, vec!["HD17 ZZE".to_string(), "YA66 PLM".to_string()]);
}
