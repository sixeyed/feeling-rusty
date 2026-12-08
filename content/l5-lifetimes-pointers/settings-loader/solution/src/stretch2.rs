//! Stretch 2: getting the type back out of the box.

use std::error::Error;

use crate::{apply_line, BadNumber, OutOfRange, Settings};

/// Reads settings like [`load`](crate::load), except that a number out of
/// range is skipped: that setting keeps the value it had, and loading carries
/// on. Any other error stops the load.
pub fn load_or_default(text: &str) -> Result<Settings, Box<dyn Error>> {
    let mut settings = Settings::default();
    for line in text.lines() {
        if let Err(err) = apply_line(&mut settings, line) {
            if !err.is::<OutOfRange>() {
                return Err(err);
            }
        }
    }
    Ok(settings)
}

/// What the settings screen tells the user to do about an error.
pub fn advice(err: &(dyn Error + 'static)) -> String {
    if let Some(range) = err.downcast_ref::<OutOfRange>() {
        format!(
            "set {} to a number from {} to {}",
            range.key, range.min, range.max
        )
    } else if let Some(bad) = err.downcast_ref::<BadNumber>() {
        format!("set {} to a whole number", bad.key)
    } else {
        err.to_string()
    }
}
