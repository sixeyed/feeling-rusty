//! The pull request's description, in `PR.md`, as CONTRIBUTING.md asks for
//! it, and the two open review comments that were right. Clippy and rustfmt
//! are checked separately.

use std::fs;
use std::path::{Path, PathBuf};

use hourline_cli::{run, CliError, Io};
use hourline_core::Date;

const HEADINGS: [&str; 3] = ["What changed", "Why", "How it was tested"];

/// The fewest words of prose, outside code, that a part of the description
/// can have.
const FEWEST_WORDS: usize = 12;

fn project_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "could not read {}: {error}. Write the description in PR.md, next to Cargo.toml",
            path.display()
        )
    })
}

/// The heading a line is, without its `#`s, if it is one.
fn heading(line: &str) -> Option<&str> {
    let text = line.trim_start().strip_prefix('#')?;
    let text = text.trim_start_matches('#');
    text.starts_with(' ').then(|| text.trim())
}

/// Where each of the three headings is in `lines`, in the order the
/// description has them.
fn heading_lines(lines: &[&str]) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (number, line) in lines.iter().enumerate() {
        if let Some(text) = heading(line) {
            if let Some(name) = HEADINGS
                .iter()
                .find(|name| name.eq_ignore_ascii_case(text.trim_end_matches(':')))
            {
                found.push((number, *name));
            }
        }
    }
    found
}

/// The text under each heading, up to the next of the three headings or the
/// `Closes` line.
fn sections() -> Vec<(&'static str, String)> {
    let description = project_file("PR.md");
    let lines: Vec<&str> = description.lines().collect();
    let found = heading_lines(&lines);
    let mut sections = Vec::new();
    for (index, (start, name)) in found.iter().enumerate() {
        let end = found.get(index + 1).map_or(lines.len(), |(next, _)| *next);
        let body: Vec<&str> = lines[start + 1..end]
            .iter()
            .copied()
            .filter(|line| !is_closes_line(line))
            .collect();
        sections.push((*name, body.join("\n")));
    }
    sections
}

fn section(name: &str) -> String {
    sections()
        .into_iter()
        .find(|(found, _)| *found == name)
        .map(|(_, body)| body)
        .unwrap_or_else(|| panic!("PR.md has no `## {name}` heading"))
}

fn is_closes_line(line: &str) -> bool {
    let words: Vec<String> = line
        .split_whitespace()
        .map(|word| word.to_lowercase())
        .collect();
    words.len() == 2 && ["closes", "fixes", "resolves"].contains(&words[0].as_str())
}

/// The prose in `text`: everything outside fenced code blocks and `inline
/// code`.
fn prose(text: &str) -> String {
    let mut prose = String::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        for (index, piece) in line.split('`').enumerate() {
            if index % 2 == 0 {
                prose.push_str(piece);
                prose.push(' ');
            }
        }
        prose.push('\n');
    }
    prose
}

fn words(text: &str) -> usize {
    text.split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count()
}

#[test]
fn the_description_has_the_three_headings_in_order() {
    let description = project_file("PR.md");
    let lines: Vec<&str> = description.lines().collect();
    let found: Vec<&str> = heading_lines(&lines)
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(
        found, HEADINGS,
        "CONTRIBUTING.md: describe the pull request under the headings `## What changed`, \
         `## Why` and `## How it was tested`, in that order, each once"
    );
}

#[test]
fn each_part_says_something_in_words() {
    for (name, body) in sections() {
        let count = words(&prose(&body));
        assert!(
            count >= FEWEST_WORDS,
            "`## {name}` has {count} words of prose outside code; write at least \
             {FEWEST_WORDS}, in sentences, for someone who hasn't seen the code"
        );
    }
}

#[test]
fn what_changed_says_what_the_command_does_not_which_files() {
    let body = section("What changed");
    for needed in ["hourline gaps", "--at-least"] {
        assert!(
            body.contains(needed),
            "`## What changed` should say what someone using hourline can now do, \
             and it doesn't mention `{needed}`"
        );
    }
    let lower = body.to_lowercase();
    for file in [".rs", "crates/", "cargo.toml", "readme.md", "changelog.md"] {
        assert!(
            !lower.contains(file),
            "`## What changed` lists files (`{file}`): the diff already shows those. \
             Say what the change does instead"
        );
    }
}

#[test]
fn how_it_was_tested_says_what_was_run() {
    let body = section("How it was tested");
    assert!(
        body.contains("cargo test"),
        "`## How it was tested` should say which tests you ran, and how: `cargo test ...`"
    );
}

#[test]
fn the_last_line_closes_the_issue() {
    let description = project_file("PR.md");
    let last = description
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .unwrap_or_default();
    assert!(
        !last.contains("#140"),
        "#140 is the pull request itself; the last line names the issue it closes"
    );
    assert!(
        is_closes_line(last) && last.ends_with("#78"),
        "CONTRIBUTING.md: end the description with a line `Closes #NNN` for the issue \
         the pull request closes, but the last line is: {last}"
    );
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
            !text.contains("=\"allow\""),
            "CONTRIBUTING.md: fix clippy's warnings rather than allowing them in {manifest}"
        );
    }
    assert!(
        !root.join(".cargo").exists(),
        "a .cargo folder can change how clippy runs; the project doesn't have one"
    );
}

#[test]
fn the_two_open_comments_that_were_right_are_applied() {
    let date = Date::new(2026, 11, 2).expect("a date");
    assert_eq!(
        format!("[{:<16}][{:>16}]", date.long(), date.long()),
        "[Mon 2 Nov 2026  ][  Mon 2 Nov 2026]",
        "comment 3: `LongDate`'s `Display` should honour widths, as `Duration`'s does"
    );
    let mut stdin = "".as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: date,
    };
    let error = run(&["gaps", "--by", "week", "-"], &mut io).expect_err("`gaps` has no `--by`");
    assert!(matches!(error, CliError::Usage(_)), "{error:?}");
    assert_eq!(
        error.to_string(),
        "`--by` is not an option for `gaps`, which takes only `--at-least`",
        "comment 2: an unknown option's message should say what `gaps` does take"
    );
}
