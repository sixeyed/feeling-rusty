use std::sync::Arc;

use l6_call_centre::stretch1::{go_on_shift, staff, Answers, Operator};
use l6_call_centre::{Call, PriceList};

/// Compiles only if `T` is `Send`: it may be moved to another thread.
fn assert_send<T: Send>() {}

/// Compiles only if `T` is `Sync`: a `&T` may be shared between threads.
fn assert_sync<T: Sync>() {}

fn prices() -> Arc<PriceList> {
    Arc::new(PriceList::new(&[("Daytime", 12), ("Evening", 5)]))
}

#[test]
fn an_operator_answers_with_the_script_and_a_price() {
    let team = staff(&prices(), "Thanks for calling Bellwether", &["Ana", "Ben"]);
    assert_eq!(team[0].name(), "Ana");
    assert_eq!(
        team[0].answer(&Call::new("Ada", "Evening", 12)),
        "Thanks for calling Bellwether, Ana speaking. Ada: 12 minutes on Evening is 60p."
    );
    assert_eq!(
        team[1].answer(&Call::new("Cy", "Platinum", 3)),
        "Thanks for calling Bellwether, Ben speaking. Cy: we have no Platinum plan."
    );
}

#[test]
fn every_operator_shares_the_one_price_list() {
    let prices = prices();
    let team = staff(&prices, "Hello", &["Ana", "Ben", "Cat"]);
    assert_eq!(team.len(), 3);
    assert_eq!(Arc::strong_count(&prices), 4);
}

#[test]
fn operators_and_price_lists_can_go_to_other_threads() {
    assert_send::<Operator>();
    assert_send::<PriceList>();
    assert_sync::<PriceList>();
    assert_send::<Arc<PriceList>>();
}

#[test]
fn an_operator_goes_on_shift_on_another_thread() {
    let mut team = staff(&prices(), "Bellwether", &["Ana"]);
    let ana = team.remove(0);
    let shift = go_on_shift(
        ana,
        vec![
            Call::new("Ada", "Evening", 2),
            Call::new("Bo", "Daytime", 3),
        ],
    );
    assert_eq!(
        shift.join().unwrap(),
        [
            "Bellwether, Ana speaking. Ada: 2 minutes on Evening is 10p.",
            "Bellwether, Ana speaking. Bo: 3 minutes on Daytime is 36p.",
        ]
    );
}

#[test]
fn the_whole_team_goes_on_shift_at_once() {
    let team = staff(&prices(), "Bellwether", &["Ana", "Ben"]);
    let queues = vec![
        vec![Call::new("Ada", "Evening", 4)],
        vec![Call::new("Bo", "Daytime", 5), Call::new("Cy", "Evening", 6)],
    ];
    let shifts: Vec<_> = team
        .into_iter()
        .zip(queues)
        .map(|(operator, calls)| go_on_shift(operator, calls))
        .collect();
    let heard: Vec<Vec<String>> = shifts.into_iter().map(|s| s.join().unwrap()).collect();
    assert_eq!(
        heard[0],
        ["Bellwether, Ana speaking. Ada: 4 minutes on Evening is 20p."]
    );
    assert_eq!(
        heard[1],
        [
            "Bellwether, Ben speaking. Bo: 5 minutes on Daytime is 60p.",
            "Bellwether, Ben speaking. Cy: 6 minutes on Evening is 30p.",
        ]
    );
}

/// A recorded message: not an operator, but it answers calls.
struct Recording {
    message: String,
}

impl Answers for Recording {
    fn answer(&self, call: &Call) -> String {
        format!("{}: {}", call.caller, self.message)
    }
}

#[test]
fn anything_that_answers_calls_can_go_on_shift() {
    let after_hours = Recording {
        message: String::from("we're closed, please call back at nine"),
    };
    let heard = go_on_shift(after_hours, vec![Call::new("Ed", "Daytime", 3)])
        .join()
        .unwrap();
    assert_eq!(heard, ["Ed: we're closed, please call back at nine"]);
}
