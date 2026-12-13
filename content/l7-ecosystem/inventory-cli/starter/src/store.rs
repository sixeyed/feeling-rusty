//! Loading and saving the inventory file.
//!
//! The file is pretty-printed JSON so it can be read and diffed by hand.

use crate::error::{InventoryError, Result};
use crate::model::Inventory;
use std::fs;
use std::io;
use std::path::Path;

/// The file used when nothing else is asked for.
pub const DEFAULT_FILE: &str = "inventory.json";

/// Loads the inventory from `path`.
///
/// A file that does not exist yet is an empty inventory, so the first `add`
/// on a new machine just works.
pub fn load(path: &Path) -> Result<Inventory> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Inventory::new()),
        Err(source) => {
            return Err(InventoryError::Io {
                path: path.to_path_buf(),
                source,
            })
        }
    };
    serde_json::from_str(&text).map_err(|source| InventoryError::Format {
        path: path.to_path_buf(),
        source,
    })
}

/// Saves the inventory to `path`, replacing whatever was there.
pub fn save(path: &Path, inventory: &Inventory) -> Result<()> {
    let text =
        serde_json::to_string_pretty(inventory).map_err(|source| InventoryError::Format {
            path: path.to_path_buf(),
            source,
        })?;
    fs::write(path, text + "\n").map_err(|source| InventoryError::Io {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Item;
    use std::path::PathBuf;

    /// A directory of a test's own under the system temp directory,
    /// removed with everything in it when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(test: &str) -> Scratch {
            let dir =
                std::env::temp_dir().join(format!("inventory-store-{}-{test}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }

        fn file(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_missing_file_is_an_empty_inventory() {
        let scratch = Scratch::new("missing");
        let path = scratch.file("does-not-exist.json");
        assert_eq!(load(&path).unwrap(), Inventory::new());
    }

    #[test]
    fn what_is_saved_can_be_loaded() {
        let scratch = Scratch::new("round-trip");
        let path = scratch.file("round-trip.json");
        let mut inventory = Inventory::new();
        inventory
            .add(Item::new("bolt-m8", "M8 bolt", 40, 12))
            .unwrap();

        save(&path, &inventory).unwrap();

        assert_eq!(load(&path).unwrap(), inventory);
    }

    #[test]
    fn a_broken_file_is_a_format_error_naming_the_file() {
        let scratch = Scratch::new("broken");
        let path = scratch.file("broken.json");
        fs::write(&path, "{ not json").unwrap();

        let error = load(&path).unwrap_err();

        assert!(matches!(error, InventoryError::Format { .. }));
        assert!(error.to_string().contains("broken.json"));
    }
}
