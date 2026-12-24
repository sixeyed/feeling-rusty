//! The next key is caught early: a `.env` file is ignored wherever it is, an
//! `ApiKey`'s `Debug` output doesn't show the key, and nothing under a
//! `src/` or `tests/` folder looks like a Tallowbook key.
//!
//! No key-shaped text appears in this file: the keys the tests need are put
//! together when they run, so the scan doesn't find them here.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use hourline_cli::invoice::ApiKey;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A key in Tallowbook's shape, made of `groups`.
fn key_of(groups: [&str; 5]) -> String {
    let mut key = String::from("TLWB");
    for group in groups {
        key.push('-');
        key.push_str(group);
    }
    key
}

/// The `.gitignore` rule that ignores `path`, as `git check-ignore -v`
/// gives it (`<file>:<line>:<pattern>`), or `None`. Your and the system's
/// git configuration are ignored.
fn ignored_by(path: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["check-ignore", "-v", "--no-index", path])
        .current_dir(root())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .expect("git runs");
    let text = String::from_utf8_lossy(&out.stdout);
    let rule = text.split('\t').next().unwrap_or_default().trim();
    (out.status.success() && !rule.is_empty()).then(|| rule.to_string())
}

/// Whether `text`, just after a `TLWB-`, carries on as a key: five groups of
/// four capital letters or digits, joined by `-`.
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

#[test]
fn a_dot_env_file_is_ignored_wherever_it_is() {
    for path in [".env", "crates/hourline-cli/.env", "samples/.env"] {
        match ignored_by(path) {
            None => panic!(
                "{path} isn't ignored, so `git add -A` would commit a .env file and the keys \
                 in it. Add a rule to .gitignore that ignores a file called .env in any folder"
            ),
            Some(rule) if rule.starts_with(".git/") => panic!(
                "{path} is ignored by {rule}, which is in .git/ and so only in your copy of \
                 the repository. The rule belongs in .gitignore, where it's committed and \
                 works for everyone"
            ),
            Some(_) => {}
        }
    }
    assert!(
        ignored_by("target/debug/hourline").is_some(),
        ".gitignore no longer ignores target/: keep its `/target` rule"
    );
}

#[test]
fn an_api_key_s_debug_output_hides_the_key() {
    let groups = ["Q4ZT", "8MNC", "W2HL", "6RXP", "J5DA"];
    let key = ApiKey::new(key_of(groups));
    for shown in [format!("{key:?}"), format!("{key:#?}")] {
        assert!(
            shown.contains("ApiKey"),
            "the Debug output should still say what it is, ApiKey: {shown}"
        );
        if let Some(group) = groups.iter().find(|group| shown.contains(*group)) {
            panic!(
                "an ApiKey's Debug output shows the key (the group {group} is in it), so \
                 `{{:?}}` in a log line or an error message would leak it: {shown}"
            );
        }
    }
    let wrapped = format!("{:?}", Some(&key));
    assert!(
        !groups.iter().any(|group| wrapped.contains(group)),
        "the key shows when the ApiKey is inside something else's Debug output: {wrapped}"
    );
}

#[test]
fn the_key_itself_is_still_there_for_the_import_file() {
    let key = key_of(["Q4ZT", "8MNC", "W2HL", "6RXP", "J5DA"]);
    assert_eq!(
        ApiKey::new(key.as_str()).as_str(),
        key,
        "hiding the key from Debug mustn't change what as_str gives: the import file needs it"
    );
}

#[test]
fn nothing_under_src_or_tests_looks_like_a_tallowbook_key() {
    let mut packages = vec![root().to_path_buf()];
    if let Ok(crates) = fs::read_dir(root().join("crates")) {
        packages.extend(crates.flatten().map(|entry| entry.path()));
    }
    let mut found = Vec::new();
    for package in packages {
        for folder in ["src", "tests"] {
            let mut files = Vec::new();
            files_under(&package.join(folder), &mut files);
            for file in files {
                let Ok(text) = fs::read_to_string(&file) else {
                    continue;
                };
                for (number, line) in text.lines().enumerate() {
                    let shaped = line.match_indices("TLWB-").any(|(at, prefix)| {
                        rest_is_key_shaped(&line.as_bytes()[at + prefix.len()..])
                    });
                    if shaped {
                        let shown = file.strip_prefix(root()).unwrap_or(&file);
                        found.push(format!("{}:{}", shown.display(), number + 1));
                    }
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "these lines have something shaped like a Tallowbook key on them (`TLWB-` and five \
         groups of four capital letters and digits). A scanner can't tell a test's pretend key \
         from a real one, so test data uses one that isn't key-shaped, such as `test-key`:\n{}",
        found.join("\n")
    );
}
