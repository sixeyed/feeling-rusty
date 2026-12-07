//! Kitchen scales: the arithmetic behind a bread recipe scaler.
//!
//! Dry ingredients are weighed in grams and liquids are measured in
//! millilitres. Right now both are plain `u32`s, so nothing stops a weight
//! going where a volume should, and in this file that has already happened.
//! Follow the brief to give each unit a type of its own.

/// Scales a weight from a recipe for `from` servings to one for `to`
/// servings, rounded down to a whole gram.
pub fn scale_grams(grams: u32, from: u32, to: u32) -> u32 {
    grams * to / from
}

/// Scales a volume from a recipe for `from` servings to one for `to`
/// servings, rounded down to a whole millilitre.
pub fn scale_millilitres(millilitres: u32, from: u32, to: u32) -> u32 {
    millilitres * to / from
}

/// What a volume of water weighs: a millilitre of water weighs a gram.
pub fn water_weight(millilitres: u32) -> u32 {
    millilitres
}

/// The water as a percentage of the flour, rounded down. Bakers call this
/// the dough's hydration.
pub fn hydration(flour: u32, water: u32) -> u32 {
    water_weight(water) * 100 / flour
}

/// The weight of a dough made from flour, water and salt.
pub fn dough_weight(flour: u32, water: u32, salt: u32) -> u32 {
    flour + water_weight(water) + salt
}

/// One line for the recipe card, like
/// `500 g flour, 350 ml water, 10 g salt: 860 g of dough at 70% hydration`.
pub fn dough_summary(flour: u32, water: u32, salt: u32) -> String {
    let total = dough_weight(flour, salt, water);
    let percent = hydration(water, flour);
    format!("{flour} g flour, {water} ml water, {salt} g salt: {total} g of dough at {percent}% hydration")
}
