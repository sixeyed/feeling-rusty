//! Counting how often a member has to ask what comes next.

use crate::Member;

impl Member {
    /// The song after `current` on the set list: `None` if `current` is the
    /// last song or isn't on the list. Every call counts as a look.
    pub fn whats_next(&self, current: &str) -> Option<String> {
        self.looks.set(self.looks.get() + 1);
        let set_list = self.set_list.borrow();
        let songs = set_list.songs();
        let at = songs.iter().position(|song| song == current)?;
        songs.get(at + 1).cloned()
    }

    /// How many times this member has asked what comes next.
    pub fn looks(&self) -> u32 {
        self.looks.get()
    }
}
