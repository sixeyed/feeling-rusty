//! Settings loader: reads an application's settings from text, one
//! `key = value` line each.
//!
//! The loader's functions return `Box<dyn Error>`, so `?` takes any error.
//! Two failures carry their details in error types of their own,
//! [`OutOfRange`] and [`BadNumber`]; the rest are messages.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

pub mod stretch2;
pub mod stretch3;

/// The application's settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// How many worker threads to start, from 1 to 64.
    pub workers: u32,
    /// How long to wait for a reply, in seconds, from 1 to 300.
    pub timeout: u32,
    /// Whether to log every request.
    pub verbose: bool,
}

impl Default for Settings {
    /// Four workers, a thirty-second timeout, and quiet logs.
    fn default() -> Self {
        Settings {
            workers: 4,
            timeout: 30,
            verbose: false,
        }
    }
}

/// A number that was read but is outside the range its setting allows.
#[derive(Debug, Clone, PartialEq)]
pub struct OutOfRange {
    pub key: String,
    pub value: u32,
    pub min: u32,
    pub max: u32,
}

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} must be from {} to {}, not {}",
            self.key, self.min, self.max, self.value
        )
    }
}

impl Error for OutOfRange {}

/// A value that should have been a number and couldn't be read as one.
/// The parse error that says why is its source.
#[derive(Debug, Clone, PartialEq)]
pub struct BadNumber {
    pub key: String,
    pub cause: ParseIntError,
}

impl fmt::Display for BadNumber {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} is not a valid number", self.key)
    }
}

impl Error for BadNumber {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

/// Reads settings from text, starting from the defaults. Each line is read
/// with [`apply_line`], and the first line that fails stops the load.
pub fn load(text: &str) -> Result<Settings, Box<dyn Error>> {
    let mut settings = Settings::default();
    for line in text.lines() {
        apply_line(&mut settings, line)?;
    }
    Ok(settings)
}

/// Applies one line of settings text. Blank lines and lines starting with
/// `#` change nothing.
pub fn apply_line(settings: &mut Settings, line: &str) -> Result<(), Box<dyn Error>> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(());
    }
    let (key, value) = line
        .split_once('=')
        .ok_or_else(|| format!("no '=' in {line:?}"))?;
    let (key, value) = (key.trim(), value.trim());
    match key {
        "workers" => settings.workers = number(key, value, 1, 64)?,
        "timeout" => settings.timeout = number(key, value, 1, 300)?,
        "verbose" => settings.verbose = value.parse()?,
        _ => return Err(format!("unknown setting {key:?}").into()),
    }
    Ok(())
}

/// Reads `value` as the number for `key`, which must be from `min` to `max`.
fn number(key: &str, value: &str, min: u32, max: u32) -> Result<u32, Box<dyn Error>> {
    let number: u32 = value.parse().map_err(|cause| BadNumber {
        key: key.to_string(),
        cause,
    })?;
    if number < min || number > max {
        return Err(Box::new(OutOfRange {
            key: key.to_string(),
            value: number,
            min,
            max,
        }));
    }
    Ok(number)
}
