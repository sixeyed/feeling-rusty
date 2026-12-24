//! Checks the paperwork that CONTRIBUTING.md asks for. The regression test,
//! clippy and rustfmt are checked separately.

use std::fs;
use std::path::{Path, PathBuf};

fn project_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()))
}

/// The lines between the `## [Unreleased]` heading and the next `## `
/// heading.
fn unreleased() -> Vec<String> {
    let changelog = project_file("CHANGELOG.md");
    let mut found = false;
    let mut inside = false;
    let mut lines = Vec::new();
    for line in changelog.lines() {
        if line.starts_with("## ") {
            inside = line.trim() == "## [Unreleased]";
            found |= inside;
        } else if inside {
            lines.push(line.trim().to_string());
        }
    }
    assert!(found, "CHANGELOG.md has lost its `## [Unreleased]` heading");
    lines
}

/// The bullets under `### Fixed` in the Unreleased section, in lower case.
fn fixed_bullets() -> Vec<String> {
    let mut under_fixed = false;
    let mut bullets = Vec::new();
    for line in unreleased() {
        if line.starts_with("### ") {
            under_fixed = line == "### Fixed";
        } else if under_fixed && (line.starts_with("- ") || line.starts_with("* ")) {
            bullets.push(line.to_lowercase());
        }
    }
    bullets
}

/// The `[dependencies]` table of a manifest, as its lines.
fn dependencies(manifest: &str) -> Vec<String> {
    manifest
        .lines()
        .skip_while(|line| line.trim() != "[dependencies]")
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// Every `.rs` file under `dir`, however deep.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    files
}

#[test]
fn unreleased_section_has_a_fixed_heading() {
    assert!(
        unreleased().iter().any(|line| line == "### Fixed"),
        "bug fixes go under `### Fixed` in the Unreleased section"
    );
}

#[test]
fn a_fixed_bullet_tells_users_about_the_weeks() {
    assert!(
        fixed_bullets().iter().any(|bullet| bullet.contains("week")
            && (bullet.contains("sunday") || bullet.contains("monday"))),
        "add a bullet under `### Fixed` that tells users what was wrong with weeks, \
         from their side: which day went where"
    );
}

#[test]
fn fixed_bullets_are_written_for_users() {
    for bullet in fixed_bullets() {
        for code in ["week_start", "date::", "hourline_core", "hourline-core"] {
            assert!(
                !bullet.contains(code),
                "CONTRIBUTING.md rule 4: \"say what was wrong from their side, not which \
                 function you edited\". This bullet names the code (`{code}`): {bullet}"
            );
        }
    }
}

#[test]
fn the_bullet_names_the_issue_it_fixes() {
    assert!(
        fixed_bullets()
            .iter()
            .any(|bullet| bullet.contains("week") && bullet.contains("#121")),
        "CONTRIBUTING.md: end the bullet with the issue's number, as in `(#121)`"
    );
}

#[test]
fn released_sections_are_untouched() {
    let changelog = project_file("CHANGELOG.md");
    for released in [
        "## [0.4.0] - 2026-10-05",
        "## [0.3.1] - 2026-08-17",
        "## [0.3.0] - 2026-07-27",
        "## [0.2.0] - 2026-06-08",
        "## [0.1.0] - 2026-05-04",
    ] {
        assert!(changelog.contains(released), "missing `{released}`");
    }
    let unreleased_at = changelog
        .find("## [Unreleased]")
        .expect("an Unreleased heading");
    let latest_at = changelog.find("## [0.4.0]").expect("a 0.4.0 heading");
    assert!(unreleased_at < latest_at, "Unreleased belongs at the top");
}

#[test]
fn no_lint_is_silenced() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = rust_files(&root.join("src"));
    for member in ["hourline-core", "hourline-report", "hourline-cli"] {
        sources.extend(rust_files(&root.join("crates").join(member).join("src")));
    }
    for path in sources {
        let code: String = fs::read_to_string(&path)
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        for silencer in [
            "allow(clippy",
            "expect(clippy",
            "allow(warnings",
            "allow(unused",
        ] {
            assert!(
                !code.contains(silencer),
                "CONTRIBUTING.md: fix clippy's warnings rather than silencing them, but {} has `{silencer}`",
                path.strip_prefix(root).unwrap_or(&path).display()
            );
        }
    }
    for manifest in [
        "Cargo.toml",
        "crates/hourline-core/Cargo.toml",
        "crates/hourline-report/Cargo.toml",
        "crates/hourline-cli/Cargo.toml",
    ] {
        let text: String = project_file(manifest).split_whitespace().collect();
        assert!(
            !text.contains("=\"allow\"") && !text.contains("level=\"allow\""),
            "CONTRIBUTING.md: fix clippy's warnings rather than allowing them in {manifest}"
        );
    }
    assert!(
        !root.join(".cargo").exists(),
        "a .cargo folder can change how clippy runs; the project doesn't have one"
    );
}

#[test]
fn version_number_and_dependencies_are_unchanged() {
    let root = project_file("Cargo.toml");
    assert!(
        root.contains("version = \"0.4.0\""),
        "the version in [workspace.package] is bumped at release time, not in a fix"
    );
    for member in ["hourline-core", "hourline-report", "hourline-cli"] {
        let manifest = project_file(&format!("crates/{member}/Cargo.toml"));
        let outside: Vec<String> = dependencies(&manifest)
            .into_iter()
            .filter(|line| !line.starts_with("hourline-"))
            .collect();
        assert!(
            outside.is_empty(),
            "CONTRIBUTING.md: no new dependencies, but {member} has {outside:?}"
        );
    }
}
