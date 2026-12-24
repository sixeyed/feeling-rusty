//! A scan for Tallowbook keys: the test fails if anything under a `src/` or
//! `tests/` folder of the workspace looks like one, so a key pasted into the
//! code or a test is caught by `cargo test --workspace`, in CI and before
//! review, rather than by Tallowbook's scanners once it's public.
//!
//! A key is `TLWB-` and five groups of four capital letters and digits. Test
//! data that needs a key uses one that isn't shaped like that, such as
//! `test-key`, so the scan never has to tell a real key from a pretend one.

use std::fs;
use std::path::{Path, PathBuf};

/// The start of every Tallowbook key.
const PREFIX: &str = "TLWB-";

/// Whether `text`, which starts just after a `TLWB-`, carries on as a key:
/// five groups of four capital letters or digits, joined by `-`.
fn rest_is_key_shaped(text: &[u8]) -> bool {
    let shape = b"xxxx-xxxx-xxxx-xxxx-xxxx";
    text.len() >= shape.len()
        && shape.iter().zip(text).all(|(want, got)| match want {
            b'x' => got.is_ascii_uppercase() || got.is_ascii_digit(),
            _ => got == want,
        })
        && !text
            .get(shape.len())
            .is_some_and(|next| next.is_ascii_alphanumeric())
}

/// The line numbers in `text` with something key-shaped on them.
fn key_shaped_lines(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| {
            line.match_indices(PREFIX)
                .any(|(at, _)| rest_is_key_shaped(&line.as_bytes()[at + PREFIX.len()..]))
        })
        .map(|(number, _)| number + 1)
        .collect()
}

/// Every file under `dir`, however deep.
fn files_under(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// The `src/` and `tests/` folders of the root package and of each crate.
fn folders_to_scan(root: &Path) -> Vec<PathBuf> {
    let mut packages = vec![root.to_path_buf()];
    if let Ok(crates) = fs::read_dir(root.join("crates")) {
        packages.extend(crates.flatten().map(|entry| entry.path()));
    }
    packages
        .iter()
        .flat_map(|package| [package.join("src"), package.join("tests")])
        .collect()
}

#[test]
fn the_shape_is_a_key_and_nothing_else() {
    // Built here, so that this file has no key-shaped text of its own.
    let key = [PREFIX, "AB12-CD34-EF56-GH78-JK90"].concat();
    assert_eq!(key_shaped_lines(&format!("let key = \"{key}\";")), [1]);
    assert_eq!(key_shaped_lines(&format!("one\n{key}\n")), [2]);
    for not_a_key in [
        "test-key",
        "TLWB-AB12-CD34",
        "TLWB-ab12-cd34-ef56-gh78-jk90",
    ] {
        assert!(key_shaped_lines(not_a_key).is_empty(), "{not_a_key}");
    }
    assert!(key_shaped_lines(&format!("{key}X")).is_empty());
}

#[test]
fn no_file_in_src_or_tests_holds_a_key() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for folder in folders_to_scan(root) {
        let mut files = Vec::new();
        files_under(&folder, &mut files);
        for file in files {
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            for line in key_shaped_lines(&text) {
                let shown = file.strip_prefix(root).unwrap_or(&file);
                found.push(format!("{}:{line}", shown.display()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "these lines have something shaped like a Tallowbook key on them. Take it out, \
         revoke it if it's real, and read keys from TALLOWBOOK_KEY; test data uses a key \
         that isn't key-shaped, such as `test-key`:\n{}",
        found.join("\n")
    );
}
