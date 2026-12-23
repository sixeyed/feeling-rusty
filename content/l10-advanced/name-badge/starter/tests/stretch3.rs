//! These tests call `derive_badge` directly rather than through the
//! compiler, so they can read the error it gives back: its message, and the
//! line and column it points at.

use std::fs;
use std::path::Path;

// The macro's own expand.rs, compiled again here as an ordinary module. The
// wrapper module stands in for badge-derive's crate root, so a module that
// expand.rs declares is found in badge-derive/src/expand/, as in the macro.
#[allow(dead_code)]
#[path = "../badge-derive/src"]
mod badge_derive_src {
    pub mod expand;
}
use badge_derive_src::expand;

/// Parses `source` as the compiler would hand it to the derive, and expands
/// it. A test that expects an error unwraps that with `expect_err`.
fn expand(source: &str) -> syn::Result<proc_macro2::TokenStream> {
    let input: syn::DeriveInput = syn::parse_str(source).expect("the test's input parses");
    expand::derive_badge(input)
}

/// The (line, column) where `token` first appears in `source`: lines count
/// from 1 and columns from 0, as `proc_macro2` counts them.
fn place_of(source: &str, token: &str) -> (usize, usize) {
    for (index, line) in source.lines().enumerate() {
        if let Some(column) = line.find(token) {
            return (index + 1, line[..column].chars().count());
        }
    }
    panic!("`{token}` isn't in the test's input");
}

/// Fails unless the error starts at one of `tokens` in `source`.
fn assert_points_at(error: &syn::Error, source: &str, tokens: &[&str]) {
    let start = error.span().start();
    let found = (start.line, start.column);
    let expected: Vec<(usize, usize)> = tokens.iter().map(|t| place_of(source, t)).collect();
    assert!(
        expected.contains(&found),
        "the error \"{error}\" points at line {}, column {}; it should point at one of {tokens:?}, at {expected:?}",
        found.0,
        found.1,
    );
}

const ENUM: &str = "\
/// What colour lanyard to hand out.
#[derive(Badge)]
pub enum Lanyard {
    Red,
    Blue,
}";

const UNION: &str = "\
#[derive(Badge)]
pub union Bits {
    whole: u32,
    halves: [u16; 2],
}";

const TUPLE: &str = "\
#[derive(Badge)]
pub struct Pass(String, u8);";

const UNKNOWN_OPTION: &str = "\
#[derive(Badge)]
pub struct Speaker {
    name: String,
    #[badge(colour = \"red\")]
    talk: String,
}";

#[test]
fn an_enum_is_refused_at_the_enum() {
    let error = expand(ENUM).expect_err("an enum can't have a badge");
    assert_eq!(
        error.to_string(),
        "Badge can't be derived for an enum: a badge needs a struct with named fields"
    );
    assert_points_at(&error, ENUM, &["enum", "Lanyard"]);
}

#[test]
fn a_union_is_refused_at_the_union() {
    let error = expand(UNION).expect_err("a union can't have a badge");
    assert_eq!(
        error.to_string(),
        "Badge can't be derived for a union: a badge needs a struct with named fields"
    );
    assert_points_at(&error, UNION, &["union", "Bits"]);
}

#[test]
fn a_tuple_struct_is_refused_at_its_fields() {
    let error = expand(TUPLE).expect_err("a tuple struct has no field names");
    assert_eq!(
        error.to_string(),
        "Badge can't be derived for a tuple struct: a badge needs a struct with named fields"
    );
    assert_points_at(&error, TUPLE, &["struct", "Pass", "(String"]);
}

#[test]
fn an_unknown_option_is_refused_at_the_option() {
    let error = expand(UNKNOWN_OPTION).expect_err("there's no colour option");
    assert_eq!(
        error.to_string(),
        "unknown badge option `colour`: expected `skip` or `label = \"...\"`"
    );
    assert_points_at(&error, UNKNOWN_OPTION, &["colour"]);
}

#[test]
fn a_label_that_isnt_a_string_is_an_error_not_a_panic() {
    let number = "struct Speaker {\n    #[badge(label = 5)]\n    name: String,\n}";
    let missing = "struct Speaker {\n    #[badge(label)]\n    name: String,\n}";
    assert!(expand(number).is_err(), "`label = 5` should be an error");
    assert!(
        expand(missing).is_err(),
        "`label` with no value should be an error"
    );
}

#[test]
fn a_struct_with_named_fields_still_expands() {
    let source = "struct Speaker {\n    name: String,\n    #[badge(skip)]\n    email: String,\n}";
    let tokens = expand(source).expect("a struct with named fields has a badge");
    assert!(tokens.to_string().contains("Speaker"));
}

/// The docs in this crate's `src/`, `///` and `//!` lines, with the markers
/// taken off.
fn doc_lines() -> Vec<String> {
    let mut lines = Vec::new();
    let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).expect("src/ can be read") {
            let path = entry.expect("src/ can be read").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = fs::read_to_string(&path).expect("a source file can be read");
                for line in text.lines() {
                    let line = line.trim_start();
                    if let Some(doc) = line.strip_prefix("///").or(line.strip_prefix("//!")) {
                        lines.push(doc.trim().to_string());
                    }
                }
            }
        }
    }
    lines
}

#[test]
fn the_docs_show_that_an_enum_does_not_compile() {
    let mut found = false;
    let mut fence: Option<(bool, String)> = None;
    for line in doc_lines() {
        match fence.take() {
            None => {
                if let Some(info) = line.strip_prefix("```") {
                    let compile_fail = info
                        .split(|c: char| c == ',' || c.is_whitespace())
                        .any(|word| word == "compile_fail");
                    fence = Some((compile_fail, String::new()));
                }
            }
            Some((compile_fail, body)) if line.starts_with("```") => {
                let body: String = body.split_whitespace().collect();
                if compile_fail
                    && body.contains("derive(")
                    && body.contains("Badge")
                    && body.contains("enum")
                {
                    found = true;
                }
            }
            Some((compile_fail, body)) => fence = Some((compile_fail, body + " " + &line)),
        }
    }
    assert!(
        found,
        "no doc test marked compile_fail derives Badge on an enum: add one to the docs in src/lib.rs"
    );
}
