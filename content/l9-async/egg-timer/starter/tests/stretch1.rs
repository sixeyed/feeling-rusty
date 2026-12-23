mod common;

use std::task::Poll;
use std::thread;

use common::{ms, poll_once, within_five_real_seconds, WakeCounter};
use l9_egg_timer::EggTimer;

#[test]
fn a_timer_is_pending_until_it_rings() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let (mut timer, ringer) = EggTimer::new();
    assert_eq!(poll_once(&mut timer, &waker), Poll::Pending);
    assert_eq!(poll_once(&mut timer, &waker), Poll::Pending);
    assert_eq!(
        counter.wakes(),
        0,
        "a timer that hasn't rung shouldn't wake anyone: only the ringer does that"
    );
    ringer.ring();
    assert_eq!(poll_once(&mut timer, &waker), Poll::Ready(()));
}

#[test]
fn ringing_from_another_thread_wakes_the_task_that_polled() {
    let counter = WakeCounter::new();
    let (mut timer, ringer) = EggTimer::new();
    assert_eq!(poll_once(&mut timer, &counter.waker()), Poll::Pending);
    thread::spawn(move || ringer.ring()).join().unwrap();
    counter.wait_for_wakes(1, "the ringer to wake the waker from the timer's poll");
    assert_eq!(counter.wakes(), 1, "one ring should wake the waker once");
    assert_eq!(poll_once(&mut timer, &counter.waker()), Poll::Ready(()));
}

#[test]
fn a_second_poll_with_a_new_waker_replaces_the_first() {
    let first = WakeCounter::new();
    let second = WakeCounter::new();
    let (mut timer, ringer) = EggTimer::new();
    assert_eq!(poll_once(&mut timer, &first.waker()), Poll::Pending);
    assert_eq!(poll_once(&mut timer, &second.waker()), Poll::Pending);
    thread::spawn(move || ringer.ring()).join().unwrap();
    second.wait_for_wakes(
        1,
        "the ringer to wake the waker from the latest poll, not the one from the first",
    );
    assert_eq!(
        first.wakes(),
        0,
        "only the waker from the latest poll should be woken: the first one is out of date"
    );
}

#[test]
fn a_timer_rung_before_its_first_poll_is_ready_at_once() {
    let counter = WakeCounter::new();
    let (mut timer, ringer) = EggTimer::new();
    ringer.ring();
    assert_eq!(poll_once(&mut timer, &counter.waker()), Poll::Ready(()));
    assert_eq!(counter.wakes(), 0);
}

#[test]
fn a_started_timer_rings_by_itself() {
    let counter = WakeCounter::new();
    let mut timer = EggTimer::start(ms(5));
    if poll_once(&mut timer, &counter.waker()) == Poll::Pending {
        counter.wait_for_wakes(1, "a timer started for 5ms to ring and wake the waker");
        assert_eq!(
            poll_once(&mut timer, &counter.waker()),
            Poll::Ready(()),
            "the timer woke the waker, but wasn't ready when it was polled again"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn egg_timers_can_be_awaited_on_tasks() {
    let eggs: Vec<_> = (1..=4)
        .map(|n| tokio::spawn(EggTimer::start(ms(n))))
        .collect();
    for egg in eggs {
        within_five_real_seconds("a spawned EggTimer to finish", egg)
            .await
            .unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_timer_rung_from_a_thread_finishes_an_awaiting_task() {
    let (timer, ringer) = EggTimer::new();
    let task = tokio::spawn(async move {
        timer.await;
        "boiled"
    });
    thread::spawn(move || ringer.ring());
    let egg = within_five_real_seconds("a task awaiting an EggTimer to finish", task)
        .await
        .unwrap();
    assert_eq!(egg, "boiled");
}
