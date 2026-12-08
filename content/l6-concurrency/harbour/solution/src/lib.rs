//! A harbour. Ships come alongside with containers, and cranes unload them.
//! Each ship sends its containers to the quay from a thread of its own, and
//! whoever is unloading takes them off the other end.

use std::sync::mpsc::{self, Receiver, SendError, Sender, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};

/// One container: its id, its weight in tonnes, and where it's going.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Container {
    pub id: String,
    pub tonnes: u32,
    pub bound_for: String,
}

impl Container {
    pub fn new(id: &str, tonnes: u32, bound_for: &str) -> Container {
        Container {
            id: id.to_string(),
            tonnes,
            bound_for: bound_for.to_string(),
        }
    }
}

/// Sends the manifest down the quay, one container at a time, in order. If
/// the quay closes, nothing more can be landed: returns what is still aboard,
/// in manifest order, starting with the container that came back.
pub fn deliver(quay: &Sender<Container>, manifest: Vec<Container>) -> Vec<Container> {
    let mut hold = manifest.into_iter();
    while let Some(container) = hold.next() {
        if let Err(SendError(bounced)) = quay.send(container) {
            let mut aboard = vec![bounced];
            aboard.extend(hold);
            return aboard;
        }
    }
    Vec::new()
}

/// Brings a ship alongside: a new thread delivers its manifest to a new quay.
/// Returns the quay's receiving end at once, with the ship's handle, which
/// gives what was left aboard when it's joined.
pub fn sail_in(manifest: Vec<Container>) -> (Receiver<Container>, JoinHandle<Vec<Container>>) {
    let (tx, rx) = mpsc::channel();
    let ship = thread::spawn(move || deliver(&tx, manifest));
    (rx, ship)
}

/// Unloads up to `count` containers, in the order they arrive, waiting for
/// each. Stops early if every ship has gone and the quay is empty.
pub fn unload(quay: &Receiver<Container>, count: usize) -> Vec<Container> {
    let mut landed = Vec::new();
    for _ in 0..count {
        match quay.recv() {
            Ok(container) => landed.push(container),
            Err(_) => break,
        }
    }
    landed
}

/// Unloads everything that comes down the quay, until every ship has gone.
pub fn unload_all(quay: Receiver<Container>) -> Vec<Container> {
    let mut landed = Vec::new();
    for container in quay {
        landed.push(container);
    }
    landed
}

/// Starts a crane on a thread of its own, unloading everything that comes
/// down the quay. Joining it gives what it landed.
pub fn start_crane(quay: Receiver<Container>) -> JoinHandle<Vec<Container>> {
    thread::spawn(move || unload_all(quay))
}

/// Brings every ship alongside at once, each on a thread of its own, all
/// delivering to one quay, and unloads them all on the calling thread. Each
/// ship's thread calls `alongside` once, before it sends anything.
pub fn harbour(ships: Vec<Vec<Container>>, alongside: fn()) -> Vec<Container> {
    let (tx, rx) = mpsc::channel();
    let fleet: Vec<JoinHandle<Vec<Container>>> = ships
        .into_iter()
        .map(|manifest| {
            let tx = tx.clone();
            thread::spawn(move || {
                alongside();
                deliver(&tx, manifest)
            })
        })
        .collect();
    drop(tx);
    let landed = unload_all(rx);
    for ship in fleet {
        ship.join().expect("a ship's thread panicked");
    }
    landed
}

/// Lands as much of the manifest as fits on a quay with room for `capacity`
/// containers, with nobody unloading. Returns the quay, and what didn't fit,
/// in manifest order.
pub fn fill_quay(
    capacity: usize,
    manifest: Vec<Container>,
) -> (Receiver<Container>, Vec<Container>) {
    let (tx, rx) = mpsc::sync_channel(capacity);
    let mut hold = manifest.into_iter();
    while let Some(container) = hold.next() {
        match tx.try_send(container) {
            Ok(()) => {}
            Err(TrySendError::Full(bounced) | TrySendError::Disconnected(bounced)) => {
                let mut aboard = vec![bounced];
                aboard.extend(hold);
                return (rx, aboard);
            }
        }
    }
    (rx, Vec::new())
}

/// Unloads a ship through a bounded quay, given as its two ends: the ship's
/// thread sends on `tx`, waiting whenever the quay is full, and the calling
/// thread is the crane, unloading from `rx`. Returns everything landed, in
/// order.
pub fn work_the_quay(
    tx: SyncSender<Container>,
    rx: Receiver<Container>,
    manifest: Vec<Container>,
) -> Vec<Container> {
    let ship = thread::spawn(move || {
        for container in manifest {
            if tx.send(container).is_err() {
                break;
            }
        }
    });
    let landed = unload_all(rx);
    ship.join().expect("the ship's thread panicked");
    landed
}
