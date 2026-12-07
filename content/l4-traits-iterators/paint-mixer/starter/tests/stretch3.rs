use std::collections::HashMap;

use l4_paint_mixer::stretch3::{tin_label, Chart, Name};
use l4_paint_mixer::Rgb;

/// Works for any text-like value, whatever its type.
fn letters<T: AsRef<str>>(text: T) -> usize {
    text.as_ref().len()
}

#[test]
fn tin_label_takes_a_str_a_string_or_a_name() {
    assert_eq!(tin_label("Harbour Blue"), "HARBOUR BLUE");
    assert_eq!(tin_label(String::from("Moss")), "MOSS");
    let name = Name::new("Sunset Orange");
    assert_eq!(tin_label(&name), "SUNSET ORANGE");
    assert_eq!(tin_label(name), "SUNSET ORANGE");
}

#[test]
fn a_name_is_trimmed_text_and_can_be_seen_as_a_str() {
    let name = Name::new(String::from("  Chalk White "));
    assert_eq!(name.as_ref(), "Chalk White");
    assert_eq!(name, Name::new("Chalk White"));
    assert_eq!(letters(&name), 11);
    assert_eq!(letters(name), 11);
}

#[test]
fn a_map_keyed_by_name_can_be_looked_up_with_a_str() {
    let mut colours: HashMap<Name, Rgb> = HashMap::new();
    colours.insert(Name::new("Moss"), Rgb::from((90, 110, 60)));
    assert_eq!(colours.get("Moss"), Some(&Rgb::from((90, 110, 60))));
    assert!(colours.contains_key("Moss"));
    assert_eq!(colours.get("Rust"), None);
    assert_eq!(colours.remove("Moss"), Some(Rgb::from((90, 110, 60))));
    assert!(colours.is_empty());
}

#[test]
fn the_chart_takes_names_as_strs_or_strings_and_finds_them_by_str() {
    let mut chart = Chart::new();
    chart.add("Harbour Blue", Rgb::from((40, 80, 120)));
    chart.add(String::from("Moss"), Rgb::from((90, 110, 60)));
    assert_eq!(chart.get("Harbour Blue"), Some(Rgb::from((40, 80, 120))));
    assert_eq!(chart.get("Moss"), Some(Rgb::from((90, 110, 60))));
    assert_eq!(chart.get("Rust"), None);
}

#[test]
fn the_chart_trims_names_and_replaces_a_colour_under_the_same_name() {
    let mut chart = Chart::new();
    chart.add(" Moss ", Rgb::from((90, 110, 60)));
    chart.add("Moss", Rgb::from((80, 100, 50)));
    assert_eq!(chart.get("Moss"), Some(Rgb::from((80, 100, 50))));
}
