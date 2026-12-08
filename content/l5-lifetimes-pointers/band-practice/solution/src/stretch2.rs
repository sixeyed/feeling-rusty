//! Suggestions and encores, built on the methods that read and change the
//! set list.

use crate::Member;

impl Member {
    /// Adds `title` to the end of the set list, unless it's already on it.
    /// Returns whether it was added.
    pub fn suggest(&self, title: &str) -> bool {
        if self.knows(title) {
            return false;
        }
        self.add_song(title);
        true
    }

    /// Plays the opener again at the end: adds the first song to the end of
    /// the set list and returns its title. `None` if the list is empty.
    pub fn encore(&self) -> Option<String> {
        let opener = self.set_list.borrow().songs().first()?.clone();
        self.add_song(&opener);
        Some(opener)
    }
}
