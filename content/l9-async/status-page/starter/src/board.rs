//! The board: the latest check of every endpoint, shared between whoever
//! checks them and whoever shows them.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use crate::{Check, Endpoint, Status};

/// The latest check of every endpoint. A handle: clones share one board,
/// so one part of the program can record checks while another reads them.
#[derive(Debug, Clone, Default)]
pub struct Board {
    latest: Arc<RwLock<BTreeMap<String, Status>>>,
}

impl Board {
    /// A board with every endpoint on it, none of them checked yet.
    pub fn new(endpoints: &[Endpoint]) -> Board {
        let latest = endpoints
            .iter()
            .map(|endpoint| (endpoint.name.clone(), Status::Unchecked))
            .collect();
        Board {
            latest: Arc::new(RwLock::new(latest)),
        }
    }

    /// Puts a check on the board, in place of the endpoint's last one.
    pub fn record(&self, check: Check) {
        let mut latest = self.latest.write().expect("the board's lock is poisoned");
        latest.insert(check.name, check.status);
    }

    /// The latest check of the endpoint called `name`, if it's on the board.
    pub fn get(&self, name: &str) -> Option<Check> {
        let latest = self.latest.read().expect("the board's lock is poisoned");
        let status = latest.get(name)?.clone();
        Some(Check {
            name: name.to_string(),
            status,
        })
    }

    /// The latest check of every endpoint, in order of name.
    pub fn all(&self) -> Vec<Check> {
        let latest = self.latest.read().expect("the board's lock is poisoned");
        latest
            .iter()
            .map(|(name, status)| Check {
                name: name.clone(),
                status: status.clone(),
            })
            .collect()
    }
}
