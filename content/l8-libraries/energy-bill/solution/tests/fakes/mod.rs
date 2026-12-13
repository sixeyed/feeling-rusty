use l8_energy_bill::{NotSent, Notifier};
use std::cell::RefCell;

/// A notifier for tests: it gets every notice through, and keeps a copy of
/// each one it was sent.
#[derive(Default)]
pub struct RecordingNotifier {
    sent: RefCell<Vec<String>>,
}

impl RecordingNotifier {
    pub fn new() -> RecordingNotifier {
        RecordingNotifier::default()
    }

    /// Every notice sent so far, oldest first.
    pub fn sent(&self) -> Vec<String> {
        self.sent.borrow().clone()
    }
}

impl Notifier for RecordingNotifier {
    fn send(&self, text: &str) -> Result<(), NotSent> {
        self.sent.borrow_mut().push(text.to_string());
        Ok(())
    }
}
