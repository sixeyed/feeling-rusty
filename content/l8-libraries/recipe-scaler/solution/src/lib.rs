#![doc = include_str!("../README.md")]
#![warn(missing_docs)]
#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc)]

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

/// How an ingredient is measured.
///
/// The unit decides how [`Recipe::scale`] rounds an amount: weights and
/// volumes go to the nearest whole gram or millilitre, and whole items
/// round up, because nobody packs half an egg.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Weighed in grams, written `g` on a card.
    Grams,
    /// Measured in millilitres, written `ml` on a card.
    Millilitres,
    /// Counted as whole items, such as eggs or lemons.
    Whole,
}

/// One line of a recipe card: an amount of something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    /// What the ingredient is, such as `"plain flour"`.
    pub name: String,
    /// How much of it, counted in the ingredient's [`unit`](Ingredient::unit).
    pub amount: u32,
    /// How the amount is measured.
    pub unit: Unit,
}

/// A recipe card: the ingredients for a number of servings.
///
/// Make one with [`Recipe::new`] or read one with [`Recipe::parse`], then
/// use [`Recipe::scale`] to pack it for a different number of people.
///
/// # Examples
///
/// The fields are private, so a recipe that serves nobody can't be written
/// as a struct literal; [`Recipe::new`] is the only way in, and it checks.
///
/// ```compile_fail
/// use l8_recipe_scaler::Recipe;
///
/// let recipe = Recipe { serves: 0, ingredients: Vec::new() };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    serves: u32,
    ingredients: Vec<Ingredient>,
}

/// Why a recipe card couldn't be read by [`Recipe::parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The card doesn't start with a `Serves` line for one or more people.
    NoServes,
    /// The line with this number, counting from 1, isn't an ingredient.
    BadLine(usize),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::NoServes => write!(f, "the card must start with a Serves line"),
            ParseError::BadLine(line) => write!(f, "line {line} isn't an ingredient"),
        }
    }
}

impl Error for ParseError {}

impl Recipe {
    /// Creates a recipe for `serves` people from its ingredients.
    ///
    /// # Panics
    ///
    /// Panics if `serves` is zero: a recipe always feeds somebody.
    ///
    /// ```should_panic
    /// use l8_recipe_scaler::Recipe;
    ///
    /// let nobody = Recipe::new(0, Vec::new());
    /// ```
    #[must_use]
    pub fn new(serves: u32, ingredients: Vec<Ingredient>) -> Recipe {
        assert!(serves > 0, "a recipe must serve at least one person");
        Recipe {
            serves,
            ingredients,
        }
    }

    /// Reads a recipe card written as text.
    ///
    /// The first line is `Serves` and a number. Each line after it is an
    /// amount, an optional unit (`g` or `ml`) and a name, such as
    /// `200 g plain flour` or `2 eggs`. Blank lines are skipped. A card
    /// written by [`Recipe::save`] reads back as the same recipe.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::NoServes`] if the card doesn't start with a
    /// `Serves` line for at least one person, and [`ParseError::BadLine`]
    /// for the first line after it that has no amount or no name.
    pub fn parse(card: &str) -> Result<Recipe, ParseError> {
        let mut lines = card
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty());
        let serves = lines
            .next()
            .and_then(|(_, line)| line.trim().strip_prefix("Serves "))
            .and_then(|count| count.trim().parse::<u32>().ok())
            .filter(|&count| count > 0)
            .ok_or(ParseError::NoServes)?;
        let ingredients = lines
            .map(|(index, line)| parse_line(line).ok_or(ParseError::BadLine(index + 1)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Recipe::new(serves, ingredients))
    }

    /// How many people the recipe serves.
    #[must_use]
    pub fn serves(&self) -> u32 {
        self.serves
    }

    /// The ingredients, in the order they're listed on the card.
    #[must_use]
    pub fn ingredients(&self) -> &[Ingredient] {
        &self.ingredients
    }

    /// Returns a copy of the recipe for a different number of people.
    ///
    /// Every amount changes in proportion. Grams and millilitres round to
    /// the nearest whole number, whole items round up, and anything that
    /// was on the card stays on it with an amount of at least 1. The
    /// recipe it's called on doesn't change.
    ///
    /// # Panics
    ///
    /// Panics if `serves` is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use l8_recipe_scaler::Recipe;
    ///
    /// let pancakes = Recipe::parse("Serves 4\n200 g plain flour\n3 eggs")?;
    /// let for_six = pancakes.scale(6);
    ///
    /// assert_eq!(for_six.ingredients()[0].amount, 300);
    /// assert_eq!(for_six.ingredients()[1].amount, 5);
    /// # Ok::<(), l8_recipe_scaler::ParseError>(())
    /// ```
    #[must_use]
    pub fn scale(&self, serves: u32) -> Recipe {
        assert!(serves > 0, "can't scale a recipe for nobody");
        let ingredients = self
            .ingredients
            .iter()
            .map(|ingredient| Ingredient {
                amount: scale_amount(ingredient, self.serves, serves),
                ..ingredient.clone()
            })
            .collect();
        Recipe::new(serves, ingredients)
    }

    /// Writes the recipe to a file as a card that [`Recipe::parse`] can read.
    ///
    /// # Errors
    ///
    /// Returns the [`io::Error`] if the file can't be written, such as when
    /// its folder doesn't exist.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use l8_recipe_scaler::Recipe;
    ///
    /// let omelette = Recipe::parse("Serves 1\n3 eggs\n10 g butter")?;
    /// omelette.save("cards/omelette.txt")?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.to_string())
    }
}

impl fmt::Display for Recipe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Serves {}", self.serves)?;
        for ingredient in &self.ingredients {
            match ingredient.unit {
                Unit::Grams => writeln!(f, "{} g {}", ingredient.amount, ingredient.name)?,
                Unit::Millilitres => writeln!(f, "{} ml {}", ingredient.amount, ingredient.name)?,
                Unit::Whole => writeln!(f, "{} {}", ingredient.amount, ingredient.name)?,
            }
        }
        Ok(())
    }
}

// The card's ingredient lines: an amount, then g or ml if it's weighed or
// measured, then the name.
fn parse_line(line: &str) -> Option<Ingredient> {
    let mut words = line.split_whitespace();
    let amount = words.next()?.parse().ok()?;
    let mut rest: Vec<&str> = words.collect();
    let unit = match rest.first() {
        Some(&"g") => Unit::Grams,
        Some(&"ml") => Unit::Millilitres,
        _ => Unit::Whole,
    };
    if unit != Unit::Whole {
        rest.remove(0);
    }
    if rest.is_empty() {
        return None;
    }
    Some(Ingredient {
        name: rest.join(" "),
        amount,
        unit,
    })
}

// Scales in u64 so a large amount for a large party can't overflow on the
// way, and never takes anything that was on the card down to nothing.
fn scale_amount(ingredient: &Ingredient, from: u32, to: u32) -> u32 {
    if ingredient.amount == 0 {
        return 0;
    }
    let total = u64::from(ingredient.amount) * u64::from(to);
    let from = u64::from(from);
    let scaled = match ingredient.unit {
        Unit::Grams | Unit::Millilitres => (total + from / 2) / from,
        Unit::Whole => total.div_ceil(from),
    };
    u32::try_from(scaled.max(1)).unwrap_or(u32::MAX)
}
