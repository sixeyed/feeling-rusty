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

#[cfg(test)]
mod from_inside;

/// Reads one field from a recipe card held as text.
///
/// `field!(card, serves: u32)` finds the line `serves: ...` in `card` and
/// parses what follows the colon as a `u32`.
#[macro_export]
macro_rules! field {
    ($card:expr, $name:ident : $ty:ty) => {
        $card
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once(':')?;
                (key.trim() == stringify!($name)).then(|| value.trim())
            })
            .and_then(|value| value.parse::<$ty>().ok())
    };
}

/// One ingredient and its weight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    /// The ingredient's name, as written in the macro call.
    pub name: &'static str,
    /// How much of it, in grams.
    pub grams: u32,
}

/// Builds a `Vec<Ingredient>` from `name => grams` pairs.
#[macro_export]
macro_rules! ingredients {
    ($($name:ident => $grams:expr),* $(,)?) => {
        vec![$($crate::Ingredient { name: stringify!($name), grams: $grams }),*]
    };
}

/// How much of something a recipe needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amount {
    /// Weighed, in grams.
    Grams(u32),
    /// Measured, in millilitres.
    Millilitres(u32),
    /// Counted: two eggs, one onion.
    Whole(u32),
}

/// One line of a recipe's list of ingredients.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The ingredient's name, as written in the macro call.
    pub name: &'static str,
    /// How much of it.
    pub amount: Amount,
}

/// A whole recipe card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    /// The recipe's name.
    pub title: String,
    /// How many people it feeds.
    pub serves: u32,
    /// The ingredients, in the order written.
    pub lines: Vec<Line>,
}

/// Builds a [`Recipe`]: a title, how many it serves, and its ingredients,
/// each weighed in `g`, measured in `ml` or counted with no unit.
#[macro_export]
macro_rules! recipe {
    (@amount $n:literal g) => {
        $crate::Amount::Grams($n)
    };
    (@amount $n:literal ml) => {
        $crate::Amount::Millilitres($n)
    };
    (@amount $n:literal) => {
        $crate::Amount::Whole($n)
    };
    (
        title: $title:expr,
        serves: $serves:expr
        $(, $name:ident => $n:literal $($unit:ident)?)*
        $(,)?
    ) => {
        $crate::Recipe {
            title: String::from($title),
            serves: $serves,
            lines: vec![$($crate::Line {
                name: stringify!($name),
                amount: $crate::recipe!(@amount $n $($unit)?),
            }),*],
        }
    };
}
