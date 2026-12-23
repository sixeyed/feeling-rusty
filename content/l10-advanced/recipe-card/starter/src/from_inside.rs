//! Tests that call the macros from inside this crate, for stretch 2.
//!
//! Inside its own crate a library has no path that starts with its own
//! name, so a macro that writes `::l10_recipe_card::Recipe` works for other
//! crates and fails here. `$crate` works from both. Declare this module in
//! `src/lib.rs` with `#[cfg(test)] mod from_inside;` and leave its tests as
//! they are.

#[test]
fn recipe_works_from_inside_the_crate() {
    let tea = crate::recipe! {
        title: "Tea",
        serves: 1,
        water => 250 ml,
        teabag => 1,
    };
    assert_eq!(tea.lines.len(), 2);
    assert_eq!(tea.lines[0].amount, crate::Amount::Millilitres(250));
    assert_eq!(tea.lines[1].amount, crate::Amount::Whole(1));
}

#[test]
fn ingredients_works_from_inside_the_crate() {
    let list = crate::ingredients![sugar => 5];
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "sugar");
    assert_eq!(list[0].grams, 5);
}
