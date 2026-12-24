//! Lints as policy: every crate in the workspace forbids `unsafe_code` and
//! denies `clippy::unwrap_used` and `clippy::dbg_macro`, tests may still
//! unwrap and use `dbg!`, and nothing in the source switches a lint off.
//! The stage's clippy check then shows the code those lints find.
//!
//! These tests read the `Cargo.toml` files as text, a line at a time, as a
//! small TOML reader would: tables, and `name = "level"` or
//! `name = { level = "level", ... }` in them.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The packages: the root's `Cargo.toml` and each crate's.
const PACKAGES: [&str; 4] = [
    "Cargo.toml",
    "crates/hourline-core/Cargo.toml",
    "crates/hourline-report/Cargo.toml",
    "crates/hourline-cli/Cargo.toml",
];

/// Every `key = value` in `toml`, by table: `[lints.clippy]` and
/// `unwrap_used = "deny"` give `("lints.clippy", "unwrap_used") = "deny"`.
/// A dotted key, `clippy.unwrap_used = "deny"` under `[lints]`, is read the
/// same way. A value that is an inline table gives its `level`.
fn entries(toml: &str) -> BTreeMap<(String, String), String> {
    let mut table = String::new();
    let mut found = BTreeMap::new();
    for line in toml.lines() {
        let line = line.split(" #").next().unwrap_or_default().trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            table = name.replace([' ', '"'], "");
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().replace(['"', ' '], "");
        let value = value.trim();
        let value = if value.starts_with('{') {
            value
                .trim_matches(|c| c == '{' || c == '}')
                .split(',')
                .filter_map(|part| part.split_once('='))
                .find(|(name, _)| name.trim() == "level")
                .map(|(_, level)| level.trim())
                .unwrap_or_default()
        } else {
            value
        };
        let value = value.trim_matches(|c| c == '"' || c == '\'').to_string();
        let (table, key) = match key.rsplit_once('.') {
            Some((prefix, last)) => (format!("{table}.{prefix}"), last.to_string()),
            None => (table.clone(), key),
        };
        found.insert((table, key), value);
    }
    found
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The level `package` gives `group::lint` (`group` is `rust` or `clippy`):
/// its own `[lints.<group>]`, or the workspace's with `[lints] workspace =
/// true`. `None` when it says nothing.
fn level(package: &str, group: &str, lint: &str) -> Option<String> {
    let own = entries(&read(package));
    if own
        .get(&("lints".into(), "workspace".into()))
        .map(String::as_str)
        == Some("true")
    {
        let workspace = entries(&read("Cargo.toml"));
        return workspace
            .get(&(format!("workspace.lints.{group}"), lint.into()))
            .cloned();
    }
    own.get(&(format!("lints.{group}"), lint.into())).cloned()
}

/// What's wrong with each package's level for `group::lint`, given the
/// levels that will do.
fn problems(group: &str, lint: &str, wanted: &[&str]) -> Vec<String> {
    PACKAGES
        .iter()
        .filter_map(|package| match level(package, group, lint) {
            Some(found) if wanted.contains(&found.as_str()) => None,
            Some(found) => Some(format!("{package} sets {lint} to \"{found}\"")),
            None => Some(format!(
                "{package} doesn't set {lint}{}",
                if entries(&read(package)).keys().any(|(t, _)| t == "lints") {
                    ""
                } else {
                    " (it has no [lints] table: a crate follows [workspace.lints] only with \
                     `[lints]` and `workspace = true`)"
                }
            )),
        })
        .collect()
}

/// Every `.rs` file under `dir`.
fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn every_crate_forbids_unsafe_code() {
    let wrong = problems("rust", "unsafe_code", &["forbid"]);
    assert!(
        wrong.is_empty(),
        "every crate should forbid unsafe_code (\"forbid\", which, unlike \"deny\", no \
         #[allow] in the code can undo). Put it in [workspace.lints.rust] in the root \
         Cargo.toml, and give each package `[lints]` with `workspace = true`:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn every_crate_denies_unwrap_and_dbg() {
    let mut wrong = problems("clippy", "unwrap_used", &["deny", "forbid"]);
    wrong.extend(problems("clippy", "dbg_macro", &["deny", "forbid"]));
    assert!(
        wrong.is_empty(),
        "every crate should deny clippy's unwrap_used and dbg_macro. Put them in \
         [workspace.lints.clippy] in the root Cargo.toml, and give each package `[lints]` \
         with `workspace = true`:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn tests_may_still_unwrap_and_use_dbg() {
    let config = ["clippy.toml", ".clippy.toml"]
        .into_iter()
        .find(|name| root().join(name).exists());
    let Some(config) = config else {
        panic!(
            "there's no clippy.toml at the root of the workspace. Without one, the two lints \
             fail every unwrap() and dbg! in the crates' tests too, which CI's `cargo clippy \
             --workspace --all-targets` lints. Clippy reads allow-unwrap-in-tests and \
             allow-dbg-in-tests there"
        );
    };
    let settings = entries(&read(config));
    for setting in ["allow-unwrap-in-tests", "allow-dbg-in-tests"] {
        assert!(
            settings
                .get(&(String::new(), setting.into()))
                .map(String::as_str)
                == Some("true"),
            "{config} should set {setting} = true, so the lint is for the code that ships \
             and not for its tests"
        );
    }
}

#[test]
fn no_lint_is_switched_off_in_the_source() {
    let mut files = Vec::new();
    rust_files(&root().join("src"), &mut files);
    for package in &PACKAGES[1..] {
        let dir = Path::new(package).parent().unwrap_or(Path::new(""));
        rust_files(&root().join(dir).join("src"), &mut files);
    }
    let mut found = Vec::new();
    for file in files {
        let text: String = read(&file.strip_prefix(root()).unwrap_or(&file).to_string_lossy())
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        for attribute in ["allow(", "expect(", "warn("] {
            for lint in ["unsafe_code", "clippy::unwrap_used", "clippy::dbg_macro"] {
                let switched_off = text.match_indices(attribute).any(|(at, _)| {
                    let inside = &text[at + attribute.len()..];
                    inside[..inside.find(')').unwrap_or(inside.len())].contains(lint)
                });
                if switched_off {
                    found.push(format!(
                        "{}: #[{attribute}{lint})]",
                        file.strip_prefix(root()).unwrap_or(&file).display()
                    ));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "a lint the workspace denies is switched off in the code, which CONTRIBUTING.md asks \
         you not to do. Fix the code the lint points at instead:\n{}",
        found.join("\n")
    );
}
