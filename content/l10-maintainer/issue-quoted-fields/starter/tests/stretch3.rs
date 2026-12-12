//! Checks the paperwork that CONTRIBUTING.md asks for. Clippy is checked
//! separately with `cargo clippy --all-targets -- -D warnings`.

use std::fs;
use std::path::Path;

fn project_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()))
}

/// The text between the `## [Unreleased]` heading and the next `## ` heading.
fn unreleased() -> String {
    let changelog = project_file("CHANGELOG.md");
    let mut section = String::new();
    let mut found = false;
    let mut inside = false;
    for line in changelog.lines() {
        if line.starts_with("## ") {
            inside = line.trim() == "## [Unreleased]";
            found |= inside;
        } else if inside {
            section.push_str(line);
            section.push('\n');
        }
    }
    assert!(found, "CHANGELOG.md has lost its `## [Unreleased]` heading");
    section
}

fn bullets(section: &str) -> Vec<String> {
    section
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("- ") || line.starts_with("* "))
        .map(str::to_lowercase)
        .collect()
}

#[test]
fn unreleased_section_has_a_fixed_heading() {
    assert!(
        unreleased().lines().any(|line| line.trim() == "### Fixed"),
        "bug fixes go under `### Fixed` in the Unreleased section"
    );
}

#[test]
fn changelog_has_an_entry_for_the_doubled_quote_fix() {
    assert!(
        bullets(&unreleased())
            .iter()
            .any(|bullet| bullet.contains("quote")),
        "add a bullet under Unreleased that tells users about the quote fix"
    );
}

#[test]
fn changelog_has_an_entry_for_the_trim_fix() {
    assert!(
        bullets(&unreleased())
            .iter()
            .any(|bullet| bullet.contains("trim")),
        "add a bullet under Unreleased that tells users about the trim fix"
    );
}

#[test]
fn each_fix_has_its_own_bullet() {
    assert!(
        bullets(&unreleased()).len() >= 2,
        "one bullet per change, please"
    );
}

#[test]
fn released_sections_are_untouched() {
    let changelog = project_file("CHANGELOG.md");
    for released in [
        "## [0.4.2] - 2026-09-14",
        "## [0.4.1] - 2026-08-03",
        "## [0.4.0] - 2026-07-20",
        "## [0.3.4] - 2026-05-11",
        "## [0.3.3] - 2026-04-02",
    ] {
        assert!(changelog.contains(released), "missing `{released}`");
    }
    let unreleased_at = changelog
        .find("## [Unreleased]")
        .expect("Unreleased heading");
    let latest_at = changelog.find("## [0.4.2]").expect("0.4.2 heading");
    assert!(unreleased_at < latest_at, "Unreleased belongs at the top");
}

#[test]
fn version_number_and_dependencies_are_unchanged() {
    let manifest = project_file("Cargo.toml");
    assert!(
        manifest.contains("version = \"0.4.2\""),
        "the version is bumped at release time, not in a fix"
    );
    let dependencies: Vec<&str> = manifest
        .lines()
        .skip_while(|line| line.trim() != "[dependencies]")
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .collect();
    assert!(
        dependencies.is_empty(),
        "CONTRIBUTING.md: no new dependencies, found {dependencies:?}"
    );
}
