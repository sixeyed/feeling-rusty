//! Kitchen scales: the arithmetic behind a bread recipe scaler.
//!
//! Dry ingredients are weighed in grams and liquids are measured in
//! millilitres. Each unit has its own type, so a weight can't be passed
//! where a volume is wanted, or the other way round.

// ---- Core: a type for each unit ----

/// A weight, in whole grams.
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct Grams(pub u32);

/// A volume, in whole millilitres.
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct Millilitres(pub u32);

/// Scales a weight from a recipe for `from` servings to one for `to`
/// servings, rounded down to a whole gram.
pub fn scale_grams(amount: Grams, from: u32, to: u32) -> Grams {
    Grams(amount.0 * to / from)
}

/// Scales a volume from a recipe for `from` servings to one for `to`
/// servings, rounded down to a whole millilitre.
pub fn scale_millilitres(amount: Millilitres, from: u32, to: u32) -> Millilitres {
    Millilitres(amount.0 * to / from)
}

/// What a volume of water weighs: a millilitre of water weighs a gram.
pub fn water_weight(water: Millilitres) -> Grams {
    Grams(water.0)
}

/// The water as a percentage of the flour, rounded down. Bakers call this
/// the dough's hydration.
pub fn hydration(flour: Grams, water: Millilitres) -> u32 {
    water_weight(water).0 * 100 / flour.0
}

/// The weight of a dough made from flour, water and salt.
pub fn dough_weight(flour: Grams, water: Millilitres, salt: Grams) -> Grams {
    Grams(flour.0 + water_weight(water).0 + salt.0)
}

/// One line for the recipe card, like
/// `500 g flour, 350 ml water, 10 g salt: 860 g of dough at 70% hydration`.
pub fn dough_summary(flour: Grams, water: Millilitres, salt: Grams) -> String {
    let total = dough_weight(flour, water, salt);
    let percent = hydration(flour, water);
    format!(
        "{} g flour, {} ml water, {} g salt: {} g of dough at {percent}% hydration",
        flour.0, water.0, salt.0, total.0
    )
}

// ---- Stretch 1: what the derives buy ----

/// The heaviest of some weights, or `None` if there are none.
pub fn heaviest(amounts: &[Grams]) -> Option<Grams> {
    let mut most = *amounts.first()?;
    for &amount in amounts {
        if amount > most {
            most = amount;
        }
    }
    Some(most)
}

// ---- Stretch 2: settings with defaults ----

/// How the scaler is set up.
#[derive(Debug, PartialEq)]
pub struct Settings {
    /// How many people the recipes in the book serve.
    pub servings: u32,
    /// The weight of the empty bowl on the scales.
    pub tare: Grams,
}

impl Default for Settings {
    /// Recipes for four, and no bowl.
    fn default() -> Self {
        Settings {
            servings: 4,
            tare: Grams::default(),
        }
    }
}

impl Settings {
    /// What is in the bowl: the reading on the scales minus the tare, and
    /// never less than nothing.
    pub fn net_weight(&self, reading: Grams) -> Grams {
        Grams(reading.0.saturating_sub(self.tare.0))
    }

    /// Scales a weight from the book's recipe size to `people` servings.
    pub fn for_people(&self, amount: Grams, people: u32) -> Grams {
        scale_grams(amount, self.servings, people)
    }
}

// ---- Stretch 3: a number of servings that can't be zero ----

/// The error from asking for zero servings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZeroServings;

/// A number of servings: always at least one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Servings(u32);

impl Servings {
    /// Servings for `count` people, or `ZeroServings` if `count` is zero.
    pub fn new(count: u32) -> Result<Servings, ZeroServings> {
        if count == 0 {
            Err(ZeroServings)
        } else {
            Ok(Servings(count))
        }
    }

    /// The number of servings.
    pub fn get(self) -> u32 {
        self.0
    }
}

impl Grams {
    /// Scales this weight from a recipe for `from` to one for `to`, rounded
    /// down. `from` can't be zero, so this can't divide by zero.
    pub fn scaled(self, from: Servings, to: Servings) -> Grams {
        Grams(self.0 * to.0 / from.0)
    }
}

impl Millilitres {
    /// Scales this volume from a recipe for `from` to one for `to`, rounded
    /// down. `from` can't be zero, so this can't divide by zero.
    pub fn scaled(self, from: Servings, to: Servings) -> Millilitres {
        Millilitres(self.0 * to.0 / from.0)
    }
}
