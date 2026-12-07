//! Changing the set list: any member can add a song or pick a new opener,
//! and the whole band sees it.

use crate::Member;

impl Member {
    /// Adds `title` to the end of the set list, for the whole band.
    pub fn add_song(&self, title: &str) {
        self.set_list.borrow_mut().add(title);
    }

    /// Makes `title` the first song, for the whole band. Returns `false`, and
    /// changes nothing, if `title` isn't on the set list.
    pub fn open_with(&self, title: &str) -> bool {
        self.set_list.borrow_mut().move_to_top(title)
    }
}
