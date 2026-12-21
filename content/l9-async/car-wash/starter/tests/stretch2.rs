//! These tests don't use `#[tokio::test]`. Each one builds a current-thread
//! runtime on a thread of its own and waits up to five real seconds for it,
//! so a test whose runtime's only thread is stuck fails with a message
//! instead of waiting for ever.

use std::future::Future;
use std::sync::mpsc as std_mpsc;
use std::thread;
use std::time::Duration;

use l9_car_wash::stretch2::{wash_in_gantry, Gantry, GantryLog};
use l9_car_wash::{Booking, Programme, Step};
use tokio::runtime::{Builder, Handle};
use tokio::sync::mpsc;

/// Runs `test` on a current-thread runtime, on a thread of its own, and
/// fails if it hasn't finished within five seconds.
fn on_one_thread<F>(waiting_for: &str, test: impl FnOnce() -> F + Send + 'static)
where
    F: Future<Output = ()>,
{
    let (done, finished) = std_mpsc::channel();
    let runtime_thread = thread::spawn(move || {
        let runtime = Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a current-thread runtime");
        runtime.block_on(test());
        let _ = done.send(());
    });
    match finished.recv_timeout(Duration::from_secs(5)) {
        Ok(()) => {}
        Err(std_mpsc::RecvTimeoutError::Timeout) => panic!(
            "still waiting after 5 seconds for {waiting_for}: \
             the attendant never answered the gantry"
        ),
        Err(std_mpsc::RecvTimeoutError::Disconnected) => {
            if let Err(panic) = runtime_thread.join() {
                std::panic::resume_unwind(panic);
            }
        }
    }
}

/// What a gantry asked the attendant: is the bay clear for this step? And
/// whether it asked from one of the runtime's threads.
struct Asked {
    plate: String,
    step: Step,
    on_the_runtime: bool,
}

/// A question from a gantry, with the channel for its answer.
struct Question {
    asked: Asked,
    answer: std_mpsc::Sender<()>,
}

/// A gantry whose all-clear waits for the attendant, an async task on this
/// runtime, to answer. The attendant answers once `before_answering` of the
/// gantries' questions have come in, and from then on at once. It hands back
/// every question it was asked.
fn gantries_and_attendant(
    gantries: usize,
    before_answering: usize,
) -> (Vec<Gantry>, tokio::task::JoinHandle<Vec<Asked>>) {
    let (ask, mut questions) = mpsc::unbounded_channel::<Question>();
    let made = (0..gantries)
        .map(|_| {
            let ask = ask.clone();
            Gantry::new(move |plate, step| {
                let (answer, answered) = std_mpsc::channel();
                let on_the_runtime = Handle::try_current().is_ok();
                let asked = Asked {
                    plate: plate.to_string(),
                    step,
                    on_the_runtime,
                };
                ask.send(Question { asked, answer })
                    .expect("the attendant is on duty");
                answered
                    .recv()
                    .expect("the attendant answers every question");
            })
        })
        .collect();
    drop(ask);
    let attendant = tokio::spawn(async move {
        let mut asked = Vec::new();
        let mut waiting = Vec::new();
        while let Some(question) = questions.recv().await {
            asked.push(question.asked);
            waiting.push(question.answer);
            if asked.len() >= before_answering {
                for answer in waiting.drain(..) {
                    let _ = answer.send(());
                }
            }
        }
        asked
    });
    (made, attendant)
}

#[test]
fn the_gantry_washes_the_car_while_the_attendant_answers() {
    on_one_thread("a Quick wash in the gantry", || async {
        let (mut gantries, attendant) = gantries_and_attendant(1, 1);
        let gantry = gantries.pop().unwrap();
        let (gantry, log) =
            wash_in_gantry(gantry, Booking::new("YD71 KMB", Programme::Quick)).await;
        assert_eq!(
            log,
            GantryLog {
                plate: "YD71 KMB".to_string(),
                steps: vec![Step::Soak, Step::Rinse, Step::Dry],
            }
        );
        drop(gantry);
        let asked = attendant.await.expect("the attendant's task should finish");
        let steps: Vec<Step> = asked.iter().map(|asked| asked.step).collect();
        assert_eq!(steps, vec![Step::Soak, Step::Rinse, Step::Dry]);
        assert!(asked.iter().all(|asked| asked.plate == "YD71 KMB"));
    });
}

#[test]
fn the_gantry_is_handed_back_for_the_next_car() {
    on_one_thread("two cars, one after the other, in the gantry", || async {
        let (mut gantries, attendant) = gantries_and_attendant(1, 1);
        let gantry = gantries.pop().unwrap();
        let (gantry, first) =
            wash_in_gantry(gantry, Booking::new("LS19 FJP", Programme::Quick)).await;
        let (gantry, second) =
            wash_in_gantry(gantry, Booking::new("HX68 RRT", Programme::Standard)).await;
        assert_eq!(first.plate, "LS19 FJP");
        assert_eq!(second.plate, "HX68 RRT");
        assert_eq!(second.steps.len(), 5);
        drop(gantry);
        let asked = attendant.await.expect("the attendant's task should finish");
        assert_eq!(
            asked.len(),
            8,
            "three questions for the Quick, five for the Standard"
        );
    });
}

#[test]
fn the_gantry_runs_on_the_runtimes_blocking_threads() {
    on_one_thread("a Works wash in the gantry", || async {
        let (mut gantries, attendant) = gantries_and_attendant(1, 1);
        let gantry = gantries.pop().unwrap();
        let (gantry, _) = wash_in_gantry(gantry, Booking::new("BD20 WXY", Programme::Works)).await;
        drop(gantry);
        let asked = attendant.await.expect("the attendant's task should finish");
        assert!(
            asked.iter().all(|asked| asked.on_the_runtime),
            "the gantry ran on a thread the runtime doesn't know about: \
             use the runtime's own threads for blocking work"
        );
    });
}

#[test]
fn two_gantries_wash_side_by_side() {
    on_one_thread("two gantries at once", || async {
        // The attendant answers nobody until both gantries have asked.
        let (mut gantries, attendant) = gantries_and_attendant(2, 2);
        let second = gantries.pop().unwrap();
        let first = gantries.pop().unwrap();
        let ((first, quick), (second, works)) = tokio::join!(
            wash_in_gantry(first, Booking::new("YA66 PLM", Programme::Quick)),
            wash_in_gantry(second, Booking::new("HD17 ZZE", Programme::Works)),
        );
        assert_eq!(quick.steps.len(), 3);
        assert_eq!(works.steps.len(), 6);
        drop((first, second));
        let asked = attendant.await.expect("the attendant's task should finish");
        assert_eq!(asked.len(), 9);
    });
}
