//! Suggestions and encores, built on the methods that read and change the
//! set list.

use crate::Member;

impl Member {
    /// Adds `title` to the end of the set list, unless it's already on it.
    /// Returns whether it was added.
    pub fn suggest(&self, title: &str) -> bool {
        let mut set_list = self.set_list.borrow_mut();
        if self.knows(title) {
            return false;
        }
        set_list.add(title);
        true
    }

    /// Plays the opener again at the end: adds the first song to the end of
    /// the set list and returns its title. `None` if the list is empty.
    pub fn encore(&self) -> Option<String> {
        let set_list = self.set_list.borrow();
        let opener = set_list.songs().first()?;
        self.add_song(opener);
        Some(opener.clone())
    }
}
