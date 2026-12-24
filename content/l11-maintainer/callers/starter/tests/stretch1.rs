//! Make the next addition free: a selection that can grow without breaking
//! anyone, next to the `Filter` the callers still use.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use hourline_core::{Filter, Selection, Timesheet};

const SHEET: &str = "\
2026-11-02 Mon
09:00-10:30  acme/website  Header layout  #design
10:30-11:00  acme/website  Call about the header  #unbilled
1h           internal      Planning  #design
2026-11-03 Tue
2h           acme/app      Checkout  #unbilled #review
45m          acme/app      Checkout fixes  #review
2026-11-10 Tue
30m          acme/app      Release  #design
";

fn sheet() -> Timesheet {
    Timesheet::parse(SHEET).expect("the test's timesheet")
}

/// The lines of the entries `selection` keeps.
fn kept(selection: &Selection) -> Vec<usize> {
    sheet()
        .select(selection)
        .entries()
        .iter()
        .map(|entry| entry.line)
        .collect()
}

#[test]
fn a_new_selection_keeps_everything() {
    assert_eq!(Selection::new(), Selection::default());
    assert_eq!(kept(&Selection::new()), [2, 3, 4, 6, 7, 9]);
}

#[test]
fn a_selection_keeps_what_a_filter_would() {
    let week = "2026-11-02..2026-11-08".parse().expect("a range");
    assert_eq!(kept(&Selection::new().within(week)), [2, 3, 4, 6, 7]);
    assert_eq!(kept(&Selection::new().project("acme")), [2, 3, 6, 7, 9]);
    assert_eq!(kept(&Selection::new().tag("#review")), [6, 7]);
    assert_eq!(
        kept(&Selection::new().project("acme").tag("design").within(week)),
        [2]
    );
}

#[test]
fn a_selection_leaves_out_a_tag() {
    assert_eq!(
        kept(&Selection::new().without_tag("unbilled")),
        [2, 4, 7, 9]
    );
    assert_eq!(
        kept(&Selection::new().without_tag("#unbilled")),
        [2, 4, 7, 9]
    );
    assert_eq!(
        kept(&Selection::new().tag("review").without_tag("unbilled")),
        [7]
    );
    assert_eq!(
        kept(
            &Selection::new()
                .without_tag("unbilled")
                .without_tag("design")
        ),
        [7],
        "calling without_tag a second time should leave out that tag as well"
    );
}

#[test]
fn a_filter_becomes_a_selection_that_keeps_the_same_entries() {
    let filters = [
        Filter::new(),
        Filter::new().project("acme").tag("review"),
        Filter {
            from: Some("2026-11-03".parse().expect("a date")),
            ..Filter::default()
        },
    ];
    for filter in filters {
        let from_filter = sheet().filter(&filter);
        assert_eq!(
            sheet().select(&Selection::from(filter.clone())),
            from_filter,
            "a selection made from {filter:?} keeps different entries"
        );
        let selection: Selection = filter.into();
        assert_eq!(
            sheet().select(&selection.without_tag("unbilled")),
            from_filter.without_tag("unbilled")
        );
    }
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

/// `text` with `//` comments (doc comments included) taken out.
fn without_comments(text: &str) -> String {
    text.lines()
        .map(|line| match line.find("//") {
            Some(at) => &line[..at],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The attributes written just before `pub struct Selection`, and what is
/// between its brackets, from whichever file in hourline-core declares it.
fn selection_declaration() -> (String, String) {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/hourline-core/src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    for file in files {
        let text = without_comments(&fs::read_to_string(&file).expect("a source file"));
        let Some(at) = text.find("pub struct Selection") else {
            continue;
        };
        // Whatever is between the item before it and the struct: its
        // attributes, since comments are gone.
        let before = &text[..at];
        let attributes = &before[before.rfind(['}', ';']).map_or(0, |end| end + 1)..];
        let after = &text[at + "pub struct Selection".len()..];
        let open = after.find(['{', '(', ';']).expect("a struct body");
        let close = match &after[open..open + 1] {
            "{" => after.find('}').expect("the end of the struct"),
            "(" => after.find(')').expect("the end of the struct"),
            _ => open,
        };
        return (attributes.to_string(), after[open..close].to_string());
    }
    panic!("no file under crates/hourline-core/src declares `pub struct Selection`");
}

#[test]
fn selection_can_grow_without_breaking_anyone() {
    let (attributes, body) = selection_declaration();
    let non_exhaustive = attributes
        .split_whitespace()
        .collect::<String>()
        .contains("#[non_exhaustive]");
    let public_fields: Vec<&str> = body
        .split([',', '{', '(', '\n'])
        .map(str::trim)
        .filter(|field| field.starts_with("pub ") || field.starts_with("pub\t"))
        .collect();
    assert!(
        non_exhaustive || public_fields.is_empty(),
        "other crates can build a Selection with a struct literal, so adding a field to it \
         later would break them, as a field on Filter does. Make its fields private, or mark \
         it #[non_exhaustive]. Public fields found: {public_fields:?}"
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
