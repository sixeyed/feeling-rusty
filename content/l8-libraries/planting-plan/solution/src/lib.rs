#![doc = include_str!("../README.md")]
#![warn(missing_docs)]
#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc)]

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

/// How a material is measured.
///
/// The unit decides how [`Plan::scale`] rounds an amount: weights and
/// volumes go to the nearest whole gram or litre, and whole items round
/// up, because nobody plants half a shrub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Weighed in grams, written `g` on a plan.
    Grams,
    /// Measured in litres, written `l` on a plan.
    Litres,
    /// Counted as whole items, such as plants or stakes.
    Whole,
}

/// One line of a planting plan: an amount of something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
    /// What the material is, such as `"wildflower seed"`.
    pub name: String,
    /// How much of it, counted in the material's [`unit`](Material::unit).
    pub amount: u32,
    /// How the amount is measured.
    pub unit: Unit,
}

/// A planting plan: the materials for a bed of a given size.
///
/// Make one with [`Plan::new`] or read one with [`Plan::parse`], then use
/// [`Plan::scale`] to fit it to a bed of a different size.
///
/// # Examples
///
/// The fields are private, so a plan can't be written as a struct literal:
/// [`Plan::new`] is the only way in, and it checks the area.
///
/// ```compile_fail
/// use l8_planting_plan::Plan;
///
/// let plan = Plan { area: 4, materials: Vec::new() };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    area: u32,
    materials: Vec<Material>,
}

/// Why a plan couldn't be read by [`Plan::parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The plan doesn't start with an `Area` line of one square metre or more.
    NoArea,
    /// The line with this number, counting from 1, isn't a material.
    BadLine(usize),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::NoArea => write!(f, "the plan must start with an Area line"),
            ParseError::BadLine(line) => write!(f, "line {line} isn't a material"),
        }
    }
}

impl Error for ParseError {}

impl Plan {
    /// Creates a plan for a bed of `area` square metres from its materials.
    ///
    /// # Panics
    ///
    /// Panics if `area` is zero: a plan always covers some ground.
    ///
    /// ```should_panic
    /// use l8_planting_plan::Plan;
    ///
    /// let nowhere = Plan::new(0, Vec::new());
    /// ```
    #[must_use]
    pub fn new(area: u32, materials: Vec<Material>) -> Plan {
        assert!(area > 0, "a plan must cover at least one square metre");
        Plan { area, materials }
    }

    /// Reads a planting plan written as text.
    ///
    /// The first line is `Area` and a number of square metres. Each line
    /// after it is an amount, an optional unit (`g` or `l`) and a name,
    /// such as `200 g grass seed` or `3 shrubs`. Blank lines are skipped. A
    /// plan written by [`Plan::save`] reads back as the same plan.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::NoArea`] if the text doesn't start with an
    /// `Area` line of at least one square metre, and [`ParseError::BadLine`]
    /// for the first line after it that has no amount or no name.
    pub fn parse(text: &str) -> Result<Plan, ParseError> {
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty());
        let area = lines
            .next()
            .and_then(|(_, line)| line.trim().strip_prefix("Area "))
            .and_then(|size| size.trim().parse::<u32>().ok())
            .filter(|&size| size > 0)
            .ok_or(ParseError::NoArea)?;
        let materials = lines
            .map(|(index, line)| parse_line(line).ok_or(ParseError::BadLine(index + 1)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Plan::new(area, materials))
    }

    /// The materials, in the order they're listed on the plan.
    #[must_use]
    pub fn materials(&self) -> &[Material] {
        &self.materials
    }

    /// Returns a copy of the plan for a bed of a different size.
    ///
    /// Every amount changes in proportion to the area. Grams and litres
    /// round to the nearest whole number, with a half rounding up; whole
    /// items always round up; and anything that was on the plan stays on it
    /// with an amount of at least 1. The plan it's called on doesn't change.
    ///
    /// # Panics
    ///
    /// Panics if `area` is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use l8_planting_plan::Plan;
    ///
    /// let lawn = Plan::parse("Area 4\n200 g grass seed\n3 shrubs")?;
    /// let bigger = lawn.scale(6);
    ///
    /// assert_eq!(bigger.materials()[0].amount, 300);
    /// assert_eq!(bigger.materials()[1].amount, 5);
    /// # Ok::<(), l8_planting_plan::ParseError>(())
    /// ```
    #[must_use]
    pub fn scale(&self, area: u32) -> Plan {
        assert!(area > 0, "can't scale a plan to no area");
        let materials = self
            .materials
            .iter()
            .map(|material| Material {
                amount: scale_amount(material, self.area, area),
                ..material.clone()
            })
            .collect();
        Plan::new(area, materials)
    }

    /// Writes the plan to a file as text that [`Plan::parse`] can read.
    ///
    /// # Errors
    ///
    /// Returns the [`io::Error`] if the file can't be written, such as when
    /// its folder doesn't exist.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use l8_planting_plan::Plan;
    ///
    /// let herbs = Plan::parse("Area 2\n6 lavender\n20 l compost")?;
    /// herbs.save("plans/herb-bed.txt")?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.to_string())
    }
}

impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Area {}", self.area)?;
        for material in &self.materials {
            match material.unit {
                Unit::Grams => writeln!(f, "{} g {}", material.amount, material.name)?,
                Unit::Litres => writeln!(f, "{} l {}", material.amount, material.name)?,
                Unit::Whole => writeln!(f, "{} {}", material.amount, material.name)?,
            }
        }
        Ok(())
    }
}

// A plan's material lines: an amount, then g or l if it's weighed or
// measured, then the name.
fn parse_line(line: &str) -> Option<Material> {
    let mut words = line.split_whitespace();
    let amount = words.next()?.parse().ok()?;
    let mut rest: Vec<&str> = words.collect();
    let unit = match rest.first() {
        Some(&"g") => Unit::Grams,
        Some(&"l") => Unit::Litres,
        _ => Unit::Whole,
    };
    if unit != Unit::Whole {
        rest.remove(0);
    }
    if rest.is_empty() {
        return None;
    }
    Some(Material {
        name: rest.join(" "),
        amount,
        unit,
    })
}

// Scales in u64 so a large amount for a large bed can't overflow on the
// way, and never takes anything that was on the plan down to nothing.
fn scale_amount(material: &Material, from: u32, to: u32) -> u32 {
    if material.amount == 0 {
        return 0;
    }
    let total = u64::from(material.amount) * u64::from(to);
    let from = u64::from(from);
    let scaled = match material.unit {
        Unit::Grams | Unit::Litres => (total + from / 2) / from,
        Unit::Whole => total.div_ceil(from),
    };
    u32::try_from(scaled.max(1)).unwrap_or(u32::MAX)
}
