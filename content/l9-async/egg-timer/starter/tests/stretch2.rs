mod common;

use std::future::Future;
use std::pin::{pin, Pin};
use std::task::Poll;
use std::thread;

use common::{poll_once, within_an_hour, WakeCounter};
use l9_egg_timer::{timed, Countdown, EggTimer, Timed};

#[test]
fn timed_counts_every_poll_of_a_countdown() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut timed_countdown = Timed::new(Countdown::new(3));
    for _ in 0..3 {
        assert_eq!(poll_once(&mut timed_countdown, &waker), Poll::Pending);
    }
    assert_eq!(
        poll_once(&mut timed_countdown, &waker),
        Poll::Ready(((), 4)),
        "a Countdown of 3 takes four polls: three Pending and one Ready"
    );
}

#[test]
fn timed_hands_its_waker_to_the_future_inside() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut timed_countdown = Timed::new(Countdown::new(2));
    while poll_once(&mut timed_countdown, &waker).is_pending() {}
    assert_eq!(
        counter.wakes(),
        2,
        "the Countdown wakes the waker in the Context it's given, once for each Pending; \
         Timed should pass its own Context on, and wake nothing itself"
    );

    let rung = WakeCounter::new();
    let (timer, ringer) = EggTimer::new();
    let mut timed_timer = Timed::new(timer);
    assert_eq!(poll_once(&mut timed_timer, &rung.waker()), Poll::Pending);
    thread::spawn(move || ringer.ring()).join().unwrap();
    rung.wait_for_wakes(1, "the EggTimer inside a Timed to wake the Timed's waker");
    assert_eq!(
        poll_once(&mut timed_timer, &rung.waker()),
        Poll::Ready(((), 2)),
        "a timer polled once before it rings and once after takes two polls"
    );
}

#[test]
fn timed_wraps_a_boxed_async_block_and_gives_back_its_output() {
    let counter = WakeCounter::new();
    let boxed: Pin<Box<dyn Future<Output = &str>>> = Box::pin(async { "soft-boiled" });
    let mut timed_egg = Timed::new(boxed);
    assert_eq!(
        poll_once(&mut timed_egg, &counter.waker()),
        Poll::Ready(("soft-boiled", 1)),
        "an async block with no await in it is ready on its first poll, and that poll counts"
    );
}

#[test]
fn timed_function_pins_any_future_in_a_box() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let mut breakfast: Timed<Pin<Box<_>>> = timed(async {
        Countdown::new(2).await;
        Countdown::new(1).await;
        "toast"
    });
    let mut polls = 0;
    let answer = loop {
        polls += 1;
        assert!(polls <= 10, "timed(..) took more than ten polls");
        if let Poll::Ready(answer) = poll_once(&mut breakfast, &waker) {
            break answer;
        }
    };
    assert_eq!(
        answer,
        ("toast", 4),
        "the async block is pending for each tick of each Countdown it awaits, three in all, then ready"
    );
}

#[test]
fn timed_wraps_a_future_pinned_on_the_stack_with_pin() {
    let counter = WakeCounter::new();
    let waker = counter.waker();
    let pinned = pin!(async {
        Countdown::new(1).await;
        2
    });
    let mut timed_eggs = Timed::new(pinned);
    assert_eq!(poll_once(&mut timed_eggs, &waker), Poll::Pending);
    assert_eq!(
        poll_once(&mut timed_eggs, &waker),
        Poll::Ready((2, 2)),
        "Timed should count every poll, the Pending ones and the Ready one"
    );
}

#[tokio::test(start_paused = true)]
async fn timed_can_be_awaited_on_tokio() {
    let (output, polls) =
        within_an_hour("a Timed Countdown to finish", Timed::new(Countdown::new(5))).await;
    assert_eq!(
        (output, polls),
        ((), 6),
        "a Countdown of 5 takes six polls under tokio, as it does by hand"
    );
}
