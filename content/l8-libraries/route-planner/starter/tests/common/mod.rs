//! Reads the workspace's manifests for the tests that check how they're written.
//!
//! This understands just enough TOML for that: tables, dotted keys, inline tables and arrays,
//! so `version.workspace = true`, `version = { workspace = true }` and a `[package.version]`
//! table holding `workspace = true` all come out as the key `package.version.workspace`.

// Each test file uses some of these helpers, not all of them.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

/// A manifest's keys, each with its full dotted name, such as `package.version.workspace`.
pub struct Manifest {
    file: String,
    keys: BTreeMap<String, String>,
}

/// Reads `file`, a manifest's path from the folder this challenge's tests run in.
pub fn manifest(file: &str) -> Manifest {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("couldn't read {file}: {e}"));
    let mut keys = BTreeMap::new();
    let mut table = String::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let mut line = without_comment(line).trim().to_string();
        // An array can carry on over several lines: gather it into one.
        while line.contains('=') && depth(&line) > 0 {
            match lines.next() {
                Some(more) => line.push_str(without_comment(more).trim()),
                None => break,
            }
        }
        let line = line.as_str();
        if let Some(header) = line.strip_prefix('[') {
            let header = header.trim_start_matches('[');
            let header = header.trim_end().trim_end_matches(']');
            table = dotted(header);
            keys.insert(table.clone(), String::new());
        } else if let Some((key, value)) = split_once_outside_quotes(line, '=') {
            add(&mut keys, &join(&table, &dotted(key)), value.trim());
        }
    }
    Manifest {
        file: file.to_string(),
        keys,
    }
}

impl Manifest {
    /// Is `key` set, or a table with that name present?
    pub fn has(&self, key: &str) -> bool {
        let below = format!("{key}.");
        self.keys.keys().any(|k| k == key || k.starts_with(&below))
    }

    /// Is `key` set to `value`? Quotes around a string value don't count.
    pub fn says(&self, key: &str, value: &str) -> bool {
        self.keys.get(key).is_some_and(|v| v == value)
    }

    /// Is `key` an array with `item` among its strings?
    pub fn lists(&self, key: &str, item: &str) -> bool {
        self.keys.get(key).is_some_and(|v| {
            v.trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .any(|entry| unquoted(entry) == item)
        })
    }

    /// The file this came from, for the tests' messages.
    pub fn file(&self) -> &str {
        &self.file
    }
}

/// How many more brackets `line` opens than it closes, outside quotes.
fn depth(line: &str) -> i32 {
    let mut depth = 0;
    let mut quote = None;
    for c in line.chars() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '[' | '{') => depth += 1,
            (None, ']' | '}') => depth -= 1,
            _ => {}
        }
    }
    depth
}

fn add(keys: &mut BTreeMap<String, String>, key: &str, value: &str) {
    if let Some(inner) = value.strip_prefix('{').and_then(|v| v.strip_suffix('}')) {
        keys.insert(key.to_string(), String::new());
        for part in split_outside_brackets(inner) {
            if let Some((k, v)) = split_once_outside_quotes(part, '=') {
                add(keys, &join(key, &dotted(k)), v.trim());
            }
        }
    } else {
        keys.insert(key.to_string(), unquoted(value).to_string());
    }
}

fn join(table: &str, key: &str) -> String {
    if table.is_empty() {
        key.to_string()
    } else {
        format!("{table}.{key}")
    }
}

/// `"package" . version` becomes `package.version`.
fn dotted(key: &str) -> String {
    key.split('.')
        .map(|part| unquoted(part.trim()))
        .collect::<Vec<_>>()
        .join(".")
}

fn unquoted(text: &str) -> &str {
    let text = text.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = text.strip_prefix(quote).and_then(|t| t.strip_suffix(quote)) {
            return inner;
        }
    }
    text
}

fn without_comment(line: &str) -> &str {
    let mut quote = None;
    for (i, c) in line.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '#') => return &line[..i],
            _ => {}
        }
    }
    line
}

fn split_once_outside_quotes(text: &str, at: char) -> Option<(&str, &str)> {
    let mut quote = None;
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, _) if c == at => return Some((&text[..i], &text[i + 1..])),
            _ => {}
        }
    }
    None
}

fn split_outside_brackets(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut quote = None;
    let mut start = 0;
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '[' | '{') => depth += 1,
            (None, ']' | '}') => depth -= 1,
            (None, ',') if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}
