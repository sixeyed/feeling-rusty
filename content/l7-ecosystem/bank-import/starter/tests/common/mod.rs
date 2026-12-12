//! A folder of its own for each test that needs real files.

use std::fs;
use std::path::{Path, PathBuf};
use std::process;

/// A new, empty folder under the system's temporary folder, named after the
/// test and this run of the tests, so no two tests share one. It's removed,
/// with everything in it, when the `Scratch` is dropped.
pub struct Scratch {
    folder: PathBuf,
}

impl Scratch {
    pub fn new(test: &str) -> Scratch {
        let folder = std::env::temp_dir().join(format!("l7-bank-import-{test}-{}", process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("couldn't make a scratch folder");
        Scratch { folder }
    }

    /// The scratch folder itself.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Writes `contents` to a file called `name` in the folder, and returns
    /// its path as text, the way a program's argument would give it.
    pub fn write(&self, name: &str, contents: &str) -> String {
        let path = self.folder.join(name);
        fs::write(&path, contents).expect("couldn't write a scratch file");
        path.to_str().expect("a scratch path is text").to_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}
