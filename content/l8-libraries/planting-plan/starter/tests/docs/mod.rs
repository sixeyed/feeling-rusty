//! Helpers that read the library's files as text, to look for what a doc
//! test can't check: that a lint is switched on, that an example carries
//! the right attribute, or that a link is written. They don't check that a
//! link resolves; `cargo doc` reports the ones that don't.

#![allow(dead_code)]

use std::fs;
use std::path::Path;

/// Every `.rs` file under `src/`, one after another, so an item can move
/// into a module without a test losing sight of it.
pub fn library_source() -> String {
    let mut files = Vec::new();
    collect_rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    files.sort();
    files
        .iter()
        .map(|file| fs::read_to_string(file).expect("can read the library's source"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn collect_rust_files(dir: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).expect("can list src/").flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rust_files(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

/// A file in the crate's folder, such as `README.md` or `Cargo.toml`.
pub fn crate_file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

/// The text of a `///` or `//!` line, without its marker, or `None` for any
/// other line.
fn doc_text(line: &str) -> Option<&str> {
    let line = line.trim_start();
    if line.starts_with("////") {
        return None;
    }
    let text = line
        .strip_prefix("///")
        .or_else(|| line.strip_prefix("//!"))?;
    Some(text.strip_prefix(' ').unwrap_or(text))
}

/// A run of doc comment lines, and the line of code it documents.
pub struct DocBlock {
    pub lines: Vec<String>,
    pub item: String,
}

/// Each run of doc comment lines in the source. A `//!` block documents
/// the crate or module it's in, so its item reads `the crate`.
pub fn doc_blocks(source: &str) -> Vec<DocBlock> {
    let mut blocks: Vec<DocBlock> = Vec::new();
    let mut in_block = false;
    let mut waiting_for_item = false;
    for line in source.lines() {
        if let Some(text) = doc_text(line) {
            if !in_block {
                let item = if line.trim_start().starts_with("//!") {
                    "the crate".to_string()
                } else {
                    String::new()
                };
                waiting_for_item = item.is_empty();
                blocks.push(DocBlock {
                    lines: Vec::new(),
                    item,
                });
            }
            blocks.last_mut().unwrap().lines.push(text.to_string());
            in_block = true;
            continue;
        }
        in_block = false;
        let code = line.trim();
        if waiting_for_item && !code.is_empty() && !code.starts_with("#[") {
            blocks.last_mut().unwrap().item = code.trim_end_matches('{').trim().to_string();
            waiting_for_item = false;
        }
    }
    blocks
}

/// The items whose docs have a `heading`, such as `"# Errors"`, with
/// nothing written under it before the next heading, example or the end
/// of the docs.
pub fn empty_sections(source: &str, heading: &str) -> Vec<String> {
    let mut empty = Vec::new();
    for block in doc_blocks(source) {
        let mut lines = block.lines.iter().map(|line| line.trim());
        while lines.any(|line| line == heading) {
            let said_something = lines
                .clone()
                .take_while(|line| !line.starts_with('#') && !line.starts_with("```"))
                .any(|line| !line.is_empty());
            if !said_something {
                empty.push(block.item.clone());
            }
        }
    }
    empty
}

/// The text of every doc comment in the source, markers removed.
pub fn all_docs(source: &str) -> String {
    doc_blocks(source)
        .into_iter()
        .map(|block| block.lines.join("\n"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `///` docs written above the item whose line starts with `pub` and
/// contains `item`, such as `"fn scale"` or `"enum Unit"`.
pub fn docs_of(source: &str, item: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let at = lines
        .iter()
        .position(|line| {
            let line = line.trim_start();
            line.starts_with("pub") && contains_word(line, item)
        })
        .unwrap_or_else(|| panic!("couldn't find `pub {item}` in src/"));
    let mut docs = Vec::new();
    for line in lines[..at].iter().rev() {
        if let Some(text) = doc_text(line) {
            docs.push(text);
        } else if !line.trim_start().starts_with("#[") {
            break;
        }
    }
    docs.reverse();
    docs.join("\n")
}

fn contains_word(line: &str, item: &str) -> bool {
    line.match_indices(item).any(|(at, _)| {
        let after = line[at + item.len()..].chars().next();
        !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

/// A fenced code block in some docs: the words after its opening fence,
/// and its lines.
pub struct Example {
    pub attributes: Vec<String>,
    pub code: String,
}

impl Example {
    pub fn has(&self, attribute: &str) -> bool {
        self.attributes.iter().any(|a| a == attribute)
    }

    /// Whether rustdoc reads it as Rust: every word after the fence is
    /// `rust` or one of rustdoc's own attributes, such as `should_panic` or
    /// `edition2021`, and none of them is another language, such as `text`.
    pub fn is_rust(&self) -> bool {
        self.attributes.iter().all(|a| {
            [
                "rust",
                "should_panic",
                "no_run",
                "compile_fail",
                "ignore",
                "test_harness",
                "standalone_crate",
            ]
            .contains(&a.as_str())
                || a.starts_with("edition")
                || a.starts_with("ignore-")
        })
    }

    /// Whether rustdoc compiles and runs it: Rust, and not marked
    /// `no_run`, `compile_fail` or `ignore`.
    pub fn runs(&self) -> bool {
        self.is_rust()
            && !["no_run", "compile_fail", "ignore"]
                .iter()
                .any(|a| self.has(a))
    }
}

/// Every fenced code block in `docs`, opened with ``` or ~~~.
pub fn examples(docs: &str) -> Vec<Example> {
    let mut found = Vec::new();
    let mut open: Option<(String, Example)> = None;
    for line in docs.lines() {
        let trimmed = line.trim_start();
        let fence = ["```", "~~~"].into_iter().find(|f| trimmed.starts_with(f));
        match (fence, open.take()) {
            (Some(f), None) => {
                let attributes = trimmed
                    .trim_start_matches(f.chars().next().unwrap())
                    .split([',', ' ', '\t'])
                    .map(|a| a.trim().to_string())
                    .filter(|a| !a.is_empty())
                    .collect();
                open = Some((
                    f.to_string(),
                    Example {
                        attributes,
                        code: String::new(),
                    },
                ));
            }
            (Some(f), Some((opened, example))) if f == opened => found.push(example),
            (_, Some((opened, mut example))) => {
                example.code.push_str(line);
                example.code.push('\n');
                open = Some((opened, example));
            }
            (None, None) => {}
        }
    }
    found
}

/// Where every link in `docs` points, written the way rustdoc reads an
/// intra-doc link: `[`Plan::scale`]`, `[scale](Plan::scale)`,
/// `[scale][Plan::scale]` or `[scale]: Plan::scale`. Backticks, a
/// leading `crate::`, a `fn@`-style prefix and a trailing `()` are dropped,
/// and `Self::` reads as `Plan::`.
pub fn links(docs: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut rest = docs;
    while let Some(open) = rest.find('[') {
        rest = &rest[open + 1..];
        let Some(close) = rest.find(']') else { break };
        let text = &rest[..close];
        let after = &rest[close + 1..];
        let target = if let Some(inner) = after.strip_prefix('(') {
            inner.split(')').next().unwrap_or("")
        } else if let Some(inner) = after.strip_prefix('[') {
            inner.split(']').next().unwrap_or("")
        } else if let Some(inner) = after.strip_prefix(':') {
            inner.lines().next().unwrap_or("")
        } else {
            text
        };
        targets.push(normalise_link(target));
        rest = after;
    }
    targets
}

fn normalise_link(target: &str) -> String {
    let target = target.trim().trim_matches('`');
    let target = target.split_once('@').map_or(target, |(_, path)| path);
    let target = target.strip_prefix("crate::").unwrap_or(target);
    let target = target.strip_suffix("()").unwrap_or(target);
    match target.strip_prefix("Self::") {
        Some(item) => format!("Plan::{item}"),
        None => target.to_string(),
    }
}

/// The source with `//` comments of every kind removed, doc comments
/// included, so a lint named in a sentence doesn't count.
pub fn code_only(source: &str) -> String {
    source
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The level each mention of `lint` sets in an attribute, such as `warn` in
/// `#![warn(missing_docs)]`, and in `[lints]` in `Cargo.toml`.
fn lint_levels(source: &str, lint: &str) -> Vec<String> {
    let mut levels = Vec::new();
    let code = code_only(source);
    for (at, _) in code.match_indices(lint) {
        let before = code[..at].chars().next_back();
        let after = code[at + lint.len()..].chars().next();
        let part_of_a_longer_name = before.is_some_and(|c| c.is_alphanumeric() || c == '_')
            || after.is_some_and(|c| c.is_alphanumeric() || c == '_');
        if part_of_a_longer_name {
            continue;
        }
        let opening = code[..at].rfind('(').unwrap_or(0);
        let level: String = code[..opening]
            .chars()
            .rev()
            .take_while(|c| c.is_alphabetic() || *c == '_')
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        levels.push(level);
    }
    for line in crate_file("Cargo.toml").lines() {
        let line = line.split('#').next().unwrap_or("");
        if let Some((name, value)) = line.split_once('=') {
            if name.trim().trim_matches('"') == lint {
                let value = value.replace(['"', '\''], "");
                for level in ["allow", "expect", "warn", "deny", "forbid"] {
                    if value.contains(level) {
                        levels.push(level.to_string());
                    }
                }
            }
        }
    }
    levels
}

/// Whether `lint` is switched on, by `warn`, `deny` or `forbid`, and never
/// switched off, by `allow` or `expect`, anywhere in the library or in
/// `Cargo.toml`.
pub fn lint_is_on(source: &str, lint: &str) -> bool {
    let levels = lint_levels(source, lint);
    let on = levels
        .iter()
        .any(|l| ["warn", "deny", "forbid"].contains(&l.as_str()));
    let off = levels
        .iter()
        .any(|l| ["allow", "expect"].contains(&l.as_str()));
    on && !off
}

/// Whether `lint` is switched off anywhere, by `allow` or `expect`.
pub fn lint_is_off(source: &str, lint: &str) -> bool {
    lint_levels(source, lint)
        .iter()
        .any(|l| ["allow", "expect"].contains(&l.as_str()))
}
