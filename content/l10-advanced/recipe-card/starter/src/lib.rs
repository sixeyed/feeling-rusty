//! Recipe card: the Larder Lane cookery school's recipes, written as
//! macros that read like the cards on the kitchen wall.
//!
//! A card `recipe!` understands builds a `Recipe`:
//!
//! ```
//! let bread = l10_recipe_card::recipe! {
//!     title: "Bread",
//!     serves: 8,
//!     flour => 1000 g,
//! };
//! assert_eq!(bread.lines[0].amount, l10_recipe_card::Amount::Grams(1000));
//! ```
//!
//! A unit it doesn't know is a mistake it catches while the code compiles,
//! not one it finds when the program runs:
//!
//! ```compile_fail
//! let bread = l10_recipe_card::recipe! {
//!     title: "Bread",
//!     serves: 8,
//!     flour => 1 kg,
//! };
//! ```
//!
//! Both doc tests are for stretch 2, so leave them here.

#![forbid(unsafe_code)]

/// Reads one field from a recipe card held as text.
///
/// `field!(card, serves: u32)` finds the line `serves: ...` in `card` and
/// parses what follows the colon as a `u32`.
#[macro_export]
macro_rules! field {
    // This arm matches anything at all, so that the tests build. Replace it
    // with one that matches `field!(card, serves: u32)`, and an expansion
    // that reads the field.
    ($($anything:tt)*) => {
        (|| -> Option<_> { todo!("write the pattern and expansion of field!") })()
    };
}
