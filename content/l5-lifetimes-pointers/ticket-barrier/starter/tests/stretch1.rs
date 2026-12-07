use l5_ticket_barrier::{Barrier, Ticket};

/// A passenger walks through. Too many bags and they're turned back; any
/// bags at all and the barrier is held open while they're wheeled through.
fn walk_through(barrier: &mut Barrier, bags: u32) -> Result<(), String> {
    let mut passage = barrier.open();
    if bags > 3 {
        return Err(format!("{bags} bags is too many"));
    }
    if bags > 0 {
        let _hold = passage.hold();
        // the bags go through here
    }
    Ok(())
}

#[test]
fn the_barrier_closes_when_the_passage_goes_out_of_scope() {
    let mut barrier = Barrier::new();
    {
        let _passage = barrier.open();
    }
    assert_eq!(barrier.log(), ["open", "closed"]);
}

#[test]
fn an_early_return_still_closes_the_barrier() {
    let mut barrier = Barrier::new();
    assert!(walk_through(&mut barrier, 5).is_err());
    assert_eq!(barrier.log(), ["open", "closed"]);
    assert!(walk_through(&mut barrier, 0).is_ok());
    assert_eq!(barrier.log(), ["open", "closed", "open", "closed"]);
}

#[test]
fn dropping_the_passage_closes_the_barrier_at_once() {
    let mut barrier = Barrier::new();
    let passage = barrier.open();
    drop(passage);
    assert_eq!(barrier.log(), ["open", "closed"]);
    // The barrier can be used again straight away.
    barrier.insert(Ticket::new(1042, "Hollin Bridge to Marram Sands"));
    let passage = barrier.open();
    drop(passage);
    assert_eq!(
        barrier.log(),
        ["open", "closed", "ticket 1042 in", "open", "closed"]
    );
}

#[test]
fn the_hold_is_released_before_the_barrier_closes() {
    let mut barrier = Barrier::new();
    {
        let mut passage = barrier.open();
        let _hold = passage.hold();
    }
    assert_eq!(barrier.log(), ["open", "held", "released", "closed"]);
}

#[test]
fn every_passage_closes_the_barrier_once() {
    let mut barrier = Barrier::new();
    for bags in [0, 2, 4] {
        let _ = walk_through(&mut barrier, bags);
    }
    assert_eq!(
        barrier.log(),
        ["open", "closed", "open", "held", "released", "closed", "open", "closed"]
    );
}
