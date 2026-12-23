mod common;

use std::task::Poll;

use common::{poll_once, within_an_hour, WakeCounter};
use l9_egg_timer::Countdown;

#[test]
fn a_countdown_of_three_is_pending_three_times_then_ready() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut countdown = Countdown::new(3);
    let polls: Vec<Poll<()>> = (0..4).map(|_| poll_once(&mut countdown, &waker)).collect();
    assert_eq!(
        polls,
        vec![Poll::Pending, Poll::Pending, Poll::Pending, Poll::Ready(())]
    );
}

#[test]
fn a_countdown_of_zero_is_ready_on_its_first_poll() {
    let counter = WakeCounter::new();
    let mut countdown = Countdown::new(0);
    assert_eq!(poll_once(&mut countdown, &counter.waker()), Poll::Ready(()));
    assert_eq!(
        counter.wakes(),
        0,
        "a future that's ready has no reason to ask to be polled again"
    );
}

#[test]
fn remaining_goes_down_one_tick_with_each_poll() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut countdown = Countdown::new(2);
    assert_eq!(countdown.remaining(), 2);
    let _ = poll_once(&mut countdown, &waker);
    assert_eq!(countdown.remaining(), 1);
    let _ = poll_once(&mut countdown, &waker);
    assert_eq!(countdown.remaining(), 0);
    let _ = poll_once(&mut countdown, &waker);
    assert_eq!(countdown.remaining(), 0);
}

#[test]
fn every_pending_poll_wakes_the_waker_before_it_returns() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut countdown = Countdown::new(3);
    for poll in 1..=3 {
        assert_eq!(poll_once(&mut countdown, &waker), Poll::Pending);
        assert_eq!(
            counter.wakes(),
            poll,
            "after {poll} Pending poll(s) the waker should have been woken {poll} time(s): \
             nothing else will wake the task, so a countdown that returns Pending must wake it first"
        );
    }
    assert_eq!(poll_once(&mut countdown, &waker), Poll::Ready(()));
    assert_eq!(
        counter.wakes(),
        3,
        "the Ready poll shouldn't wake the waker"
    );
}

#[test]
fn each_poll_wakes_the_waker_it_was_given() {
    let first = WakeCounter::new();
    let second = WakeCounter::new();
    let mut countdown = Countdown::new(2);
    let _ = poll_once(&mut countdown, &first.waker());
    let _ = poll_once(&mut countdown, &second.waker());
    assert_eq!(
        (first.wakes(), second.wakes()),
        (1, 1),
        "each poll should wake the waker in its own Context"
    );
}

#[tokio::test(start_paused = true)]
async fn a_countdown_can_be_awaited_like_any_future() {
    within_an_hour("a Countdown of 5 to finish", Countdown::new(5)).await;
}

#[tokio::test(start_paused = true)]
async fn two_countdowns_run_side_by_side_with_join() {
    within_an_hour("two Countdowns joined to finish", async {
        tokio::join!(Countdown::new(2), Countdown::new(6))
    })
    .await;
}
