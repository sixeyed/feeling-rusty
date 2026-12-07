//! Band practice: one set list, shared by every member of a band.
//!
//! The band keeps the set list, and every member who joins gets a handle on
//! the same list, not a copy of it. The list sits in a `RefCell`, so any
//! member can change it and every other member sees the change.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// The songs a band will play, in order.
#[derive(Debug, PartialEq)]
pub struct SetList {
    songs: Vec<String>,
}

impl SetList {
    /// A set list of `songs`, in the order given.
    pub fn new(songs: &[&str]) -> SetList {
        SetList {
            songs: songs.iter().map(|song| song.to_string()).collect(),
        }
    }

    /// The songs, in the order they'll be played.
    pub fn songs(&self) -> &[String] {
        &self.songs
    }

    /// Whether `title` is on the list.
    pub fn contains(&self, title: &str) -> bool {
        self.songs.iter().any(|song| song == title)
    }

    /// Adds `title` to the end of the list.
    pub fn add(&mut self, title: &str) {
        self.songs.push(title.to_string());
    }

    /// Moves `title` to the top of the list, keeping the others in order.
    /// Returns `false`, and changes nothing, if `title` isn't on the list.
    pub fn move_to_top(&mut self, title: &str) -> bool {
        match self.songs.iter().position(|song| song == title) {
            Some(at) => {
                let song = self.songs.remove(at);
                self.songs.insert(0, song);
                true
            }
            None => false,
        }
    }
}

/// A band: the set list, and the members who play it.
#[derive(Debug)]
pub struct Band {
    set_list: Rc<RefCell<SetList>>,
}

impl Band {
    /// A band that will play `set_list`.
    pub fn new(set_list: SetList) -> Band {
        Band {
            set_list: Rc::new(RefCell::new(set_list)),
        }
    }

    /// A new member, who plays `instrument` and reads the band's set list.
    pub fn join(&self, name: &str, instrument: &str) -> Member {
        Member {
            name: name.to_string(),
            instrument: instrument.to_string(),
            set_list: Rc::clone(&self.set_list),
            looks: Cell::new(0),
        }
    }

    /// The band's set list.
    pub fn set_list(&self) -> &Rc<RefCell<SetList>> {
        &self.set_list
    }
}

/// One member of a band, with their own handle on the band's set list.
#[derive(Debug)]
pub struct Member {
    name: String,
    instrument: String,
    set_list: Rc<RefCell<SetList>>,
    looks: Cell<u32>,
}

impl Member {
    /// The member's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The instrument the member plays.
    pub fn instrument(&self) -> &str {
        &self.instrument
    }

    /// The set list this member reads.
    pub fn set_list(&self) -> &Rc<RefCell<SetList>> {
        &self.set_list
    }

    /// The titles on the set list, in order.
    pub fn titles(&self) -> Vec<String> {
        self.set_list.borrow().songs().to_vec()
    }

    /// Whether `title` is on the set list.
    pub fn knows(&self, title: &str) -> bool {
        self.set_list.borrow().contains(title)
    }
}
