#![warn(missing_docs)]

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Grams,
    Millilitres,
    Whole,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    pub name: String,
    pub amount: u32,
    pub unit: Unit,
}

/// ```
/// use l8_recipe_scaler::Recipe;
///
/// let recipe = Recipe { serves: 4, ingredients: Vec::new() };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    serves: u32,
    ingredients: Vec<Ingredient>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    NoServes,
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

// Docs to follow after the launch.
#[allow(missing_docs)]
impl Recipe {
    /// ```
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

    #[must_use]
    pub fn serves(&self) -> u32 {
        self.serves
    }

    #[must_use]
    pub fn ingredients(&self) -> &[Ingredient] {
        &self.ingredients
    }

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

    /// ```
    /// use l8_recipe_scaler::Recipe;
    ///
    /// let omelette = Recipe::parse("Serves 1\n3 eggs\n10 g butter").unwrap();
    /// omelette.save("cards/omelette.txt")?;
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
