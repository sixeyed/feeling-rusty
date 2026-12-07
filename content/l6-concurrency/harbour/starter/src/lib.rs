//! A harbour. Ships come alongside with containers, and cranes unload them.
//! Each ship sends its containers to the quay from a thread of its own, and
//! whoever is unloading takes them off the other end.

use std::sync::mpsc::{Receiver, Sender};
use std::thread::JoinHandle;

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
    todo!("send {manifest:?} down {quay:?} one at a time, and keep aboard what can't be landed")
}

/// Brings a ship alongside: a new thread delivers its manifest to a new quay.
/// Returns the quay's receiving end at once, with the ship's handle, which
/// gives what was left aboard when it's joined.
pub fn sail_in(manifest: Vec<Container>) -> (Receiver<Container>, JoinHandle<Vec<Container>>) {
    todo!("open a quay and start a ship's thread delivering {manifest:?}")
}

/// Unloads up to `count` containers, in the order they arrive, waiting for
/// each. Stops early if every ship has gone and the quay is empty.
pub fn unload(quay: &Receiver<Container>, count: usize) -> Vec<Container> {
    todo!("take {count} containers off {quay:?}, or as many as come before it closes")
}
