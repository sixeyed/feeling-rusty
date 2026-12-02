#![allow(dead_code)]

use inventory::cli::{self, Command};
use inventory::Result;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

/// A directory under the system temp directory that is deleted on drop.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new() -> TempDir {
        let path = std::env::temp_dir().join(format!(
            "inventory-test-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        TempDir { path }
    }

    /// The path of a file inside the directory. The file is not created.
    pub fn file(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Splits a command line on whitespace, the way a shell would for simple input.
pub fn args(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_string).collect()
}

/// Parses a command line, panicking if it is not valid.
pub fn command(line: &str) -> Command {
    cli::parse(&args(line)).unwrap_or_else(|error| panic!("`{line}` should parse: {error}"))
}

/// Parses and runs a command line against `file`.
pub fn run(line: &str, file: &Path) -> Result<String> {
    cli::run(cli::parse(&args(line))?, file)
}

/// A temp dir holding an inventory file with bolts (40) and nuts (200).
pub fn stocked() -> (TempDir, PathBuf) {
    let dir = TempDir::new();
    let file = dir.file("inventory.json");
    run("add bolt-m8 Bolt 40 12", &file).unwrap();
    run("add nut-m8 Nut 200 5", &file).unwrap();
    (dir, file)
}

/// The path of a file in `tests/fixtures`.
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}
