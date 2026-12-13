//! Helpers shared by the test files that say `mod common;`.

// Each of those files compiles its own copy of this module, and one that
// doesn't use every helper would warn that the others are never used.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};

use l8_loyalty_card::{Card, Price};

/// A card with `stamps` stamps on it, got the way a customer gets them.
pub fn card_with(stamps: u32) -> Card {
    let mut card = Card::new();
    for _ in 0..stamps {
        assert_eq!(card.buy(), Price::Paid, "card_with({stamps})");
    }
    card
}

/// How many temporary directories this test program has made so far.
static MADE: AtomicU32 = AtomicU32::new(0);

/// A new, empty directory under the system's temporary directory, removed
/// with everything in it when the `TempDir` is dropped.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// Makes the directory. Its name has this test program's process id and
    /// a count, so no two `TempDir`s share one, even with tests running side
    /// by side.
    pub fn new() -> TempDir {
        let count = MADE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("l8-loyalty-card-{}-{count}", process::id()));
        // Left over from an earlier run that had the same process id.
        let _ = fs::remove_dir_all(&path);
        fs::create_dir(&path).expect("couldn't make a temporary directory");
        TempDir { path }
    }

    /// The directory itself.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        // A failure here can't be returned, and a panic in `drop` while a
        // test is already failing would hide why it failed.
        let _ = fs::remove_dir_all(&self.path);
    }
}
