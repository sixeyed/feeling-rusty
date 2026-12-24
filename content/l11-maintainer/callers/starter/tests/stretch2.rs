//! Retire `Timesheet::dates` without removing it: a new name, the old one
//! deprecated and forwarding, and the callers still building.

// An `#[expect(deprecated)]` that nothing triggers is an error, so the test
// that calls the old name only builds once the old name is deprecated.
#![deny(unfulfilled_lint_expectations)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use hourline_core::Timesheet;

const SHEET: &str = "\
2026-11-10 Tue
1h           acme/app      Release
2026-11-02 Mon
09:00-10:30  acme/website  Header layout
2026-11-04 Wed
30m          internal      Planning
";

fn workspace() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn date_range_runs_from_the_first_date_to_the_last() {
    let sheet = Timesheet::parse(SHEET).expect("the test's timesheet");
    let range = sheet
        .date_range()
        .expect("a timesheet with entries has a range");
    assert_eq!(range.to_string(), "2026-11-02..2026-11-10");
    assert_eq!(range.dates().count(), 9);
    assert_eq!(Timesheet::default().date_range(), None);
}

#[test]
fn the_old_name_is_deprecated_and_gives_the_same_answer() {
    let sheet = Timesheet::parse(SHEET).expect("the test's timesheet");
    #[expect(deprecated, reason = "the old name must go on working")]
    let old = sheet.dates();
    assert_eq!(old, sheet.date_range());
    #[expect(deprecated, reason = "the old name must go on working")]
    let empty = Timesheet::default().dates();
    assert_eq!(empty, None);
}

/// Every `.rs` file under `dir`.
fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("a source directory") {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// `text` with `//` comments (doc comments included) taken out, and every
/// run of whitespace made one space.
fn code_of(text: &str) -> String {
    text.lines()
        .map(|line| match line.find("//") {
            Some(at) => &line[..at],
            None => line,
        })
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The `#[deprecated(...)]` attribute on `Timesheet::dates`, with its
/// spacing made even, if it has one.
fn deprecation_of_dates() -> Option<String> {
    let src = workspace().join("crates/hourline-core/src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    for file in files {
        let code = code_of(&fs::read_to_string(&file).expect("a source file"));
        let Some(at) = code.find("pub fn dates(&self)") else {
            continue;
        };
        // The attributes between the end of the item before and the function.
        let before = &code[..at];
        let start = before.rfind(['}', ';']).map_or(0, |end| end + 1);
        let attributes = &before[start..];
        let from = attributes.find("#[deprecated")?;
        return Some(attributes[from..].trim().to_string());
    }
    None
}

/// What is between the braces of `pub fn dates(&self)`, comments aside.
fn body_of_dates() -> Option<String> {
    let src = workspace().join("crates/hourline-core/src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    for file in files {
        let code = code_of(&fs::read_to_string(&file).expect("a source file"));
        let Some(at) = code.find("pub fn dates(&self)") else {
            continue;
        };
        let after = &code[at..];
        let open = after.find('{')?;
        let mut depth = 0;
        for (index, c) in after[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(after[open + 1..open + index].to_string());
                    }
                }
                _ => {}
            }
        }
    }
    None
}

#[test]
fn the_deprecation_says_since_when_and_what_to_use_instead() {
    let attribute = deprecation_of_dates().expect(
        "`pub fn dates(&self)` in hourline-core should have a #[deprecated(...)] attribute",
    );
    let compact: String = attribute.split_whitespace().collect();
    assert!(
        compact.contains(r#"since="0.4.1""#),
        "the deprecation should say it happened in the next release, \
         with since = \"0.4.1\": {attribute}"
    );
    assert!(
        compact.contains("note=") && attribute.contains("date_range"),
        "the deprecation should have a note that names `date_range`, so that the warning \
         tells callers what to use instead: {attribute}"
    );
    let body = body_of_dates().expect("`pub fn dates(&self)` should have a body");
    assert!(
        body.contains("date_range("),
        "the old name should forward to the new one, calling `date_range`, rather than keep \
         a copy of its code that could drift apart from it: {body}"
    );
}

/// Whether `code`, with its whitespace taken out, has an `allow(...)` or an
/// `expect(...)` that names the `deprecated` lint.
fn silences_deprecated(code: &str) -> bool {
    ["allow(", "expect("].iter().any(|opening| {
        code.match_indices(opening).any(|(at, _)| {
            let inside = &code[at + opening.len()..];
            let end = inside.find(')').unwrap_or(inside.len());
            inside[..end]
                .split(',')
                .any(|lint| lint == "deprecated" || lint == "rust::deprecated")
        })
    })
}

#[test]
fn nothing_in_hourline_silences_the_deprecation() {
    let mut files = Vec::new();
    for crate_dir in ["hourline-core", "hourline-report", "hourline-cli"] {
        rust_files(
            &workspace().join("crates").join(crate_dir).join("src"),
            &mut files,
        );
    }
    rust_files(&workspace().join("src"), &mut files);
    for file in files {
        let code: String = code_of(&fs::read_to_string(&file).expect("a source file"))
            .split_whitespace()
            .collect();
        assert!(
            !silences_deprecated(&code),
            "{} silences the deprecated lint. hourline's own code should use `date_range`, \
             so the warning only reaches callers who haven't moved yet",
            file.strip_prefix(workspace()).unwrap_or(&file).display()
        );
    }
    let manifests = [
        "Cargo.toml",
        ".cargo/config.toml",
        ".cargo/config",
        "crates/hourline-core/Cargo.toml",
        "crates/hourline-report/Cargo.toml",
        "crates/hourline-cli/Cargo.toml",
    ];
    for manifest in manifests {
        let Ok(text) = fs::read_to_string(workspace().join(manifest)) else {
            continue;
        };
        assert!(
            !text.contains("deprecated"),
            "{manifest} mentions the deprecated lint; hourline's code should use `date_range` \
             instead of turning the warning off"
        );
    }
}

#[test]
fn the_changelog_says_what_is_deprecated() {
    let changelog = fs::read_to_string(workspace().join("CHANGELOG.md")).expect("CHANGELOG.md");
    let unreleased = changelog
        .split("\n## ")
        .find(|section| section.starts_with("[Unreleased]"))
        .expect("CHANGELOG.md should have an [Unreleased] section");
    let deprecated = unreleased
        .split("\n### ")
        .find(|part| part.trim_start().starts_with("Deprecated"))
        .expect("the [Unreleased] section should have a `### Deprecated` heading");
    let bullets: Vec<&str> = deprecated
        .lines()
        .filter(|line| line.trim_start().starts_with("- "))
        .collect();
    assert!(
        bullets
            .iter()
            .any(|bullet| bullet.contains("dates") && bullet.contains("date_range")),
        "under ### Deprecated, a bullet should say that `dates` is now `date_range`: {bullets:?}"
    );
    assert!(
        bullets.iter().all(|bullet| {
            let end = bullet.trim_end().trim_end_matches('.');
            end.ends_with(')') && end.rsplit_once("(#").is_some()
        }),
        "each bullet ends with the issue's number in brackets, as CONTRIBUTING.md asks: \
         {bullets:?}"
    );
}

#[test]
fn the_callers_are_as_their_authors_wrote_them() {
    common::callers_are_untouched();
}

#[test]
fn the_callers_build_and_give_the_answers_they_did() {
    common::callers_still_work();
}
