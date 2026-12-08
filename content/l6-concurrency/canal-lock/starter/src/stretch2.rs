//! Waiting for the water: boats wait at the chamber until it reaches their
//! level, and the keeper wakes them when it changes.

use std::sync::{Condvar, Mutex};

use crate::Level;

/// What the mutex guards: the level, and how many boats are waiting.
#[derive(Debug)]
struct Water {
    level: Level,
    waiting: usize,
}

/// The chamber's water level, which boats can wait on.
#[derive(Debug)]
pub struct WaterLevel {
    water: Mutex<Water>,
    changed: Condvar,
}

impl WaterLevel {
    /// A chamber whose water is at `level`, with no boats waiting.
    pub fn new(level: Level) -> WaterLevel {
        WaterLevel {
            water: Mutex::new(Water { level, waiting: 0 }),
            changed: Condvar::new(),
        }
    }

    /// How high the water is now.
    pub fn level(&self) -> Level {
        self.water.lock().unwrap().level
    }

    /// How many boats are in `wait_for` now, waiting for their level.
    pub fn waiting(&self) -> usize {
        self.water.lock().unwrap().waiting
    }

    /// The keeper fills or empties the chamber to `level`. Boats waiting
    /// for that level can go.
    pub fn set(&self, level: Level) {
        let mut water = self.water.lock().unwrap();
        water.level = level;
        // Any boat waiting in wait_for will see the new level.
    }

    /// A boat waits until the water is at `level`.
    pub fn wait_for(&self, level: Level) {
        let mut water = self.water.lock().unwrap();
        water.waiting += 1;
        // Sleep until the level changes, then see whether it's ours.
        loop {
            water = self.changed.wait(water).unwrap();
            if water.level == level {
                break;
            }
        }
        water.waiting -= 1;
    }
}
