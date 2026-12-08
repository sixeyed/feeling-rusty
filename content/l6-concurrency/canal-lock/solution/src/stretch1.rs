//! Raising a boat: the boat comes into the chamber, the sluice fills it, and
//! the boat goes out at the top.

use std::sync::Mutex;

use crate::Level;

/// Why a boat couldn't come into the chamber: another boat, named here, is
/// already in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occupied(pub String);

/// The chamber: how high its water is, the boat in it, and the boats it has
/// raised.
#[derive(Debug)]
pub struct Chamber {
    level: Level,
    boat: Option<String>,
    raised: Vec<String>,
}

impl Default for Chamber {
    fn default() -> Chamber {
        Chamber::new()
    }
}

impl Chamber {
    /// An empty chamber at the low level that hasn't raised a boat yet.
    pub fn new() -> Chamber {
        Chamber {
            level: Level::Low,
            boat: None,
            raised: Vec::new(),
        }
    }

    /// How high the water is.
    pub fn level(&self) -> Level {
        self.level
    }

    /// The boat in the chamber, if there is one.
    pub fn boat(&self) -> Option<&str> {
        self.boat.as_deref()
    }

    /// Every boat raised so far, in order.
    pub fn raised(&self) -> &[String] {
        &self.raised
    }

    /// Lets `boat` into the chamber, if no other boat is in it.
    pub fn enter(&mut self, boat: &str) -> Result<(), Occupied> {
        match &self.boat {
            Some(other) => Err(Occupied(other.clone())),
            None => {
                self.boat = Some(boat.to_string());
                Ok(())
            }
        }
    }

    /// Fills the chamber to the high level. The sluice calls this.
    pub fn fill(&mut self) {
        self.level = Level::High;
    }

    /// The boat in the chamber goes out at the top and is recorded as
    /// raised, and the chamber is emptied to the low level for the next one.
    pub fn leave(&mut self) {
        if let Some(boat) = self.boat.take() {
            self.raised.push(boat);
        }
        self.level = Level::Low;
    }
}

/// Raises `boat`: lets it into the chamber, has the sluice fill the chamber,
/// and lets it out at the top. If another boat is in the chamber, it's
/// `Err(Occupied)` with that boat's name, and the sluice isn't called.
///
/// The chamber's mutex is held only while the chamber changes, and never
/// while the sluice works: the sluice needs the chamber's mutex itself.
pub fn raise(chamber: &Mutex<Chamber>, boat: &str, sluice: impl FnOnce()) -> Result<(), Occupied> {
    chamber.lock().unwrap().enter(boat)?;
    sluice();
    chamber.lock().unwrap().leave();
    Ok(())
}
