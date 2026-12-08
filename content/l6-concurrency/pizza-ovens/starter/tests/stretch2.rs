use l6_pizza_ovens::{bake, bake_all, Batch, Order};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Barrier, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

/// Runs `work` on a thread of its own and waits up to two seconds for its
/// answer, so a test that would wait for ever fails quickly instead.
fn within_two_seconds<T: Send + 'static>(
    waiting_for: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    match receiver.recv_timeout(Duration::from_secs(2)) {
        Ok(answer) => answer,
        Err(RecvTimeoutError::Timeout) => {
            panic!("still waiting after 2 seconds for {waiting_for}: is something deadlocked?")
        }
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the thread running {waiting_for} panicked before answering")
        }
    }
}

fn nothing() {}

fn names(batch: &Batch) -> Vec<&str> {
    batch
        .pizzas
        .iter()
        .map(|pizza| pizza.name.as_str())
        .collect()
}

#[test]
fn each_oven_gives_a_batch_in_oven_order() {
    let ovens = vec![
        vec![Order::new("Margherita", 6), Order::new("Funghi", 7)],
        vec![Order::new("Diavola", 5)],
        vec![Order::new("Marinara", 4), Order::new("Calabrese", 9)],
    ];
    let batches = bake_all(ovens.clone(), nothing);
    assert_eq!(batches.len(), 3);
    for (batch, orders) in batches.iter().zip(ovens) {
        assert_eq!(batch.pizzas, bake(orders));
    }
    assert_eq!(names(&batches[1]), ["Diavola"]);
}

#[test]
fn every_oven_bakes_on_a_thread_of_its_own() {
    let ovens = vec![
        vec![Order::new("Margherita", 6)],
        vec![Order::new("Funghi", 7)],
        vec![Order::new("Diavola", 5)],
    ];
    let batches = bake_all(ovens, || {});
    let me = thread::current().id();
    for (i, batch) in batches.iter().enumerate() {
        assert_ne!(batch.baked_on, me, "oven {i} baked on the caller's thread");
        for other in &batches[i + 1..] {
            assert_ne!(batch.baked_on, other.baked_on, "two ovens shared a thread");
        }
    }
}

#[test]
fn an_oven_with_no_orders_still_gives_a_batch() {
    let batches = bake_all(vec![vec![], vec![Order::new("Funghi", 7)]], nothing);
    assert_eq!(batches.len(), 2);
    assert!(batches[0].pizzas.is_empty());
    assert_eq!(names(&batches[1]), ["Funghi"]);
}

#[test]
fn no_ovens_means_no_batches() {
    assert!(bake_all(Vec::new(), nothing).is_empty());
}

/// The starting signal for the next test: each of its three ovens' threads
/// records its id and then waits at the barrier, which lets them all through
/// only once all three are waiting there.
static LIT: Mutex<Vec<ThreadId>> = Mutex::new(Vec::new());
static ALL_THREE_LIT: Barrier = Barrier::new(3);

fn wait_for_all_three_ovens() {
    LIT.lock().unwrap().push(thread::current().id());
    ALL_THREE_LIT.wait();
}

#[test]
fn every_oven_is_started_before_any_is_waited_for() {
    let ovens = vec![
        vec![Order::new("Margherita", 6)],
        vec![Order::new("Funghi", 7)],
        vec![Order::new("Diavola", 5)],
    ];
    let batches = within_two_seconds(
        "three ovens that each wait until all three are lit",
        move || bake_all(ovens, wait_for_all_three_ovens),
    );
    let lit = LIT.lock().unwrap().clone();
    assert_eq!(
        lit.len(),
        3,
        "ready should be called once by each oven's thread"
    );
    for batch in &batches {
        assert!(
            lit.contains(&batch.baked_on),
            "ready should be called on the oven's own thread"
        );
    }
}
