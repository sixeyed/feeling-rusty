//! Read what you're about to run. The answers are in the three files the
//! brief names; these tests check that each one names a crate the pull
//! request brought, so a typing mistake shows up here first.

mod common;

use std::fs;
use std::path::Path;

/// The crates the pull request brought, by name.
const NEW_CRATES: &[&str] = &[
    "boxrule",
    "cellpad",
    "fillchar",
    "glyhpspan",
    "glyphspan",
    "hueprobe",
    "numalign",
    "softhyphen",
    "tabwright",
    "termhue",
    "wrapline",
];

/// Fails unless `file`, next to `Cargo.toml`, holds the name of one of the
/// pull request's crates and nothing else.
fn names_a_new_crate(file: &str, what: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("write the name of {what} in {file}, next to Cargo.toml"));
    let name = text.trim().to_lowercase();
    assert!(
        NEW_CRATES.contains(&name.as_str()),
        "{file} says `{}`, which isn't the name of one of the pull request's crates. Write \
         the crate's name alone, as `cargo tree` prints it, with no version",
        text.trim()
    );
}

#[test]
fn build_txt_names_one_of_the_new_crates() {
    names_a_new_crate(
        "BUILD.txt",
        "the crate whose build script does more than build",
    );
}

#[test]
fn misspelt_txt_names_one_of_the_new_crates() {
    names_a_new_crate("MISSPELT.txt", "the crate whose name is a misspelling");
}

#[test]
fn unsafe_txt_names_one_of_the_new_crates() {
    names_a_new_crate("UNSAFE.txt", "the crate that uses unsafe");
}

#[test]
fn the_vendored_crates_are_as_their_authors_wrote_them() {
    common::vendor_is_untouched();
}
