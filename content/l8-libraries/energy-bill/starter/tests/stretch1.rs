mod fakes;

use fakes::RecordingNotifier;
use l8_energy_bill::{notice, send_bill, Bill, EmailNotifier, NotSent, Notifier, Tariff};
use std::cell::Cell;
use std::time::UNIX_EPOCH;

/// A notifier that never gets through, and counts how often it was asked.
struct Unreachable {
    attempts: Cell<usize>,
}

impl Notifier for Unreachable {
    fn send(&self, _text: &str) -> Result<(), NotSent> {
        self.attempts.set(self.attempts.get() + 1);
        Err(NotSent)
    }
}

/// A notifier that fails the first time it's asked and gets through after
/// that, and counts how often it was asked.
struct FailsOnce {
    attempts: Cell<usize>,
}

impl Notifier for FailsOnce {
    fn send(&self, _text: &str) -> Result<(), NotSent> {
        self.attempts.set(self.attempts.get() + 1);
        if self.attempts.get() == 1 {
            Err(NotSent)
        } else {
            Ok(())
        }
    }
}

fn a_bill(account: &str, units: u64) -> Bill {
    Bill {
        account: String::from(account),
        issued: UNIX_EPOCH,
        days: 30,
        units,
        tariff: Tariff {
            unit_rate: 25,
            standing_charge: 51,
        },
    }
}

#[test]
fn a_notifier_is_sent_the_notice_once() {
    let bill = a_bill("WE-10442", 412);
    let fake = RecordingNotifier::new();
    let delivered = send_bill(&bill, &[&fake]);
    assert_eq!(delivered, 1, "one notifier, and it got through");
    assert_eq!(
        fake.sent(),
        vec![notice(&bill)],
        "one notice, sent once, should be all the notifier was asked to deliver"
    );
}

#[test]
fn the_fake_keeps_notices_in_the_order_they_were_sent() {
    let first = a_bill("WE-10442", 412);
    let second = a_bill("WE-20917", 96);
    let fake = RecordingNotifier::new();
    send_bill(&first, &[&fake]);
    send_bill(&second, &[&fake]);
    assert_eq!(fake.sent(), vec![notice(&first), notice(&second)]);
}

#[test]
fn a_notifier_that_never_gets_through_is_tried_three_times() {
    let bill = a_bill("WE-10442", 412);
    let unreachable = Unreachable {
        attempts: Cell::new(0),
    };
    let delivered = send_bill(&bill, &[&unreachable]);
    assert_eq!(unreachable.attempts.get(), 3, "three tries, then give up");
    assert_eq!(delivered, 0, "nothing got through");
}

#[test]
fn a_notifier_that_fails_once_is_tried_again_and_then_left_alone() {
    let bill = a_bill("WE-10442", 412);
    let fails_once = FailsOnce {
        attempts: Cell::new(0),
    };
    let delivered = send_bill(&bill, &[&fails_once]);
    assert_eq!(
        fails_once.attempts.get(),
        2,
        "it failed, so try again; the second try got through, so stop"
    );
    assert_eq!(delivered, 1);
}

#[test]
fn one_notifier_failing_does_not_stop_the_others() {
    let bill = a_bill("WE-10442", 412);
    let unreachable = Unreachable {
        attempts: Cell::new(0),
    };
    let fake = RecordingNotifier::new();
    let delivered = send_bill(&bill, &[&unreachable, &fake]);
    assert_eq!(fake.sent(), vec![notice(&bill)]);
    assert_eq!(delivered, 1, "one of the two got through");
}

#[test]
fn an_email_notifier_refuses_an_address_without_an_at() {
    let email = EmailNotifier {
        address: String::from("not an address"),
    };
    assert_eq!(email.send("Your bill is ready"), Err(NotSent));
}
