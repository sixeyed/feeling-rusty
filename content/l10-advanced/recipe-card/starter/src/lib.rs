//! Recipe card: the Larder Lane cookery school's recipes, written as
//! macros that read like the cards on the kitchen wall.
//!
//! A unit `recipe!` doesn't know is a mistake it catches while the code
//! compiles, not one it finds when the program runs. This doc test is for
//! stretch 2, so leave it here:
//!
//! ```compile_fail
//! let bread = l10_recipe_card::recipe! {
//!     title: "Bread",
//!     serves: 8,
//!     flour => 1 kg,
//! };
//! ```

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
