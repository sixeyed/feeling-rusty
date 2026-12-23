mod common;

use std::sync::mpsc;
use std::thread;

use common::{ms, within_five_seconds};
use l9_egg_timer::{block_on, thread_waker, timed, Countdown, EggTimer, Timed};

#[test]
fn block_on_gives_back_the_future_s_output() {
    let answer = within_five_seconds("block_on(async { 6 * 7 }) to return", || {
        block_on(async { 6 * 7 })
    });
    assert_eq!(answer, 42);
}

#[test]
fn block_on_runs_a_countdown_one_poll_per_wake() {
    let (output, polls) = within_five_seconds(
        "block_on of a Timed Countdown of 10,000 to return; a block_on that sleeps between polls \
         instead of parking takes far longer",
        || block_on(Timed::new(Countdown::new(10_000))),
    );
    assert_eq!((output, polls), ((), 10_001));
}

#[test]
fn the_thread_waker_unparks_the_thread_that_made_it() {
    let (sender, receiver) = mpsc::channel();
    let parked = thread::spawn(move || {
        sender.send(thread_waker()).unwrap();
        thread::park();
    });
    let waker = receiver.recv().unwrap();
    waker.wake();
    within_five_seconds("the thread to be unparked by its waker", move || {
        parked.join().unwrap()
    });
}

#[test]
fn block_on_sleeps_until_a_timer_rings_from_another_thread() {
    let ((), polls) = within_five_seconds("block_on of a Timed EggTimer to return", || {
        block_on(Timed::new(EggTimer::start(ms(20))))
    });
    assert!(
        polls <= 3,
        "a 20ms timer was polled {polls} times: block_on should park the thread while the future \
         is pending, and poll again only once it's woken"
    );
}

#[test]
fn block_on_runs_a_whole_breakfast_with_no_runtime() {
    let order = within_five_seconds("block_on of a whole breakfast to return", || {
        block_on(async {
            EggTimer::start(ms(3)).await;
            let (_, polls) = timed(async {
                Countdown::new(2).await;
                EggTimer::start(ms(2)).await;
            })
            .await;
            assert!(polls >= 3);
            "eggs and soldiers"
        })
    });
    assert_eq!(order, "eggs and soldiers");
}

#[test]
fn block_on_can_run_one_future_after_another_on_the_same_thread() {
    let answers = within_five_seconds("three block_on calls in a row to return", || {
        let first = block_on(async {
            Countdown::new(3).await;
            1
        });
        let second = block_on(async {
            EggTimer::start(ms(2)).await;
            2
        });
        let third = block_on(async { 3 });
        [first, second, third]
    });
    assert_eq!(answers, [1, 2, 3]);
}

#[test]
fn block_on_uses_no_runtime_of_tokio_s() {
    let inside_tokio = within_five_seconds("block_on to return", || {
        block_on(async { tokio::runtime::Handle::try_current().is_ok() })
    });
    assert!(
        !inside_tokio,
        "the future ran inside a tokio runtime: block_on should poll it itself"
    );
}
