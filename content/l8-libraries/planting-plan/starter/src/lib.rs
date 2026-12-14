#![warn(missing_docs)]

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Grams,
    Litres,
    Whole,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
    pub name: String,
    pub amount: u32,
    pub unit: Unit,
}

/// ```
/// use l8_planting_plan::Plan;
///
/// let plan = Plan { area: 4, materials: Vec::new() };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    area: u32,
    materials: Vec<Material>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    NoArea,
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

// Docs to follow after the spring catalogue.
#[allow(missing_docs)]
impl Plan {
    /// ```
    /// use l8_planting_plan::Plan;
    ///
    /// let nowhere = Plan::new(0, Vec::new());
    /// ```
    #[must_use]
    pub fn new(area: u32, materials: Vec<Material>) -> Plan {
        assert!(area > 0, "a plan must cover at least one square metre");
        Plan { area, materials }
    }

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

    #[must_use]
    pub fn materials(&self) -> &[Material] {
        &self.materials
    }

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

    /// ```
    /// use l8_planting_plan::Plan;
    ///
    /// let herbs = Plan::parse("Area 2\n6 lavender\n20 l compost").unwrap();
    /// herbs.save("plans/herb-bed.txt")?;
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
