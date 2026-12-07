use l5_timetable::{parse_timetable, tidy_name};
use std::borrow::Cow;

/// The same check as in stretch 2: `part` sits inside `text` in memory.
fn lies_inside(part: &str, text: &str) -> bool {
    let text_start = text.as_ptr() as usize;
    let part_start = part.as_ptr() as usize;
    part_start >= text_start && part_start + part.len() <= text_start + text.len()
}

#[test]
fn a_tidy_name_is_borrowed_not_copied() {
    let name = String::from("Château-Lérin");
    let tidied = tidy_name(&name);
    assert!(matches!(tidied, Cow::Borrowed(_)));
    assert_eq!(tidied, "Château-Lérin");
    assert_eq!(tidied.as_ptr(), name.as_ptr());
}

#[test]
fn a_name_that_only_needs_trimming_is_still_borrowed() {
    let name = String::from("  Upper Wendle ");
    let tidied = tidy_name(&name);
    assert!(matches!(tidied, Cow::Borrowed(_)));
    assert_eq!(tidied, "Upper Wendle");
    assert!(lies_inside(&tidied, &name));
}

#[test]
fn runs_of_spaces_inside_a_name_become_one_in_a_new_string() {
    let tidied = tidy_name(" Kirkby   Fell  St  Bees ");
    assert!(matches!(tidied, Cow::Owned(_)));
    assert_eq!(tidied, "Kirkby Fell St Bees");
}

#[test]
fn a_cow_can_be_used_as_a_str_and_turned_into_a_string() {
    let borrowed = tidy_name("Bérigny");
    let owned = tidy_name("Ashby  Road");
    // A Cow<str> derefs to a &str, so str methods work on it, and it can be
    // passed wherever a &str is wanted.
    assert_eq!(borrowed.len(), 8);
    let road: &str = &owned;
    assert!(road.starts_with("Ashby"));
    let names: Vec<String> = vec![borrowed.into_owned(), owned.into_owned()];
    assert_eq!(names, ["Bérigny", "Ashby Road"]);
}

#[test]
fn destinations_copies_only_the_names_that_change() {
    let text = String::from(
        "Ashcombe Central\n\
         07:15 | Millbrook Parkway | 2 | Ashby Road\n\
         08:05 | Kirkby  Fell | 1 |\n\
         08:30 | Château-Lérin | 3 | Saltmarsh\n",
    );
    let destinations = {
        let timetable = parse_timetable(&text).unwrap();
        timetable.destinations()
    };
    assert_eq!(
        destinations,
        ["Millbrook Parkway", "Kirkby Fell", "Château-Lérin"]
    );
    assert!(matches!(destinations[0], Cow::Borrowed(_)));
    assert!(matches!(destinations[1], Cow::Owned(_)));
    assert!(matches!(destinations[2], Cow::Borrowed(_)));
    assert!(lies_inside(&destinations[0], &text));
    assert!(lies_inside(&destinations[2], &text));
}
