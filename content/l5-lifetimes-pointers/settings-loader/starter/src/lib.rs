//! Settings loader: reads an application's settings from text, one
//! `key = value` line each.
//!
//! Everything here works. Every way a load can fail is a variant of
//! `SettingsError`, and a `From` impl for each standard error it wraps lets
//! `?` convert them.

use std::fmt;
use std::num::ParseIntError;
use std::str::ParseBoolError;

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

/// Everything that can go wrong reading settings.
#[derive(Debug, PartialEq)]
pub enum SettingsError {
    /// A line with no `=` in it.
    NoEquals(String),
    /// A key that isn't one of the settings.
    UnknownKey(String),
    /// A value that should have been a number.
    BadNumber(ParseIntError),
    /// A value that should have been `true` or `false`.
    BadFlag(ParseBoolError),
    /// A number outside the range its setting allows.
    OutOfRange {
        key: String,
        value: u32,
        min: u32,
        max: u32,
    },
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingsError::NoEquals(line) => write!(f, "no '=' in {line:?}"),
            SettingsError::UnknownKey(key) => write!(f, "unknown setting {key:?}"),
            SettingsError::BadNumber(cause) => write!(f, "{cause}"),
            SettingsError::BadFlag(cause) => write!(f, "{cause}"),
            SettingsError::OutOfRange {
                key,
                value,
                min,
                max,
            } => write!(f, "{key} must be from {min} to {max}, not {value}"),
        }
    }
}

impl From<ParseIntError> for SettingsError {
    fn from(cause: ParseIntError) -> Self {
        SettingsError::BadNumber(cause)
    }
}

impl From<ParseBoolError> for SettingsError {
    fn from(cause: ParseBoolError) -> Self {
        SettingsError::BadFlag(cause)
    }
}

/// Reads settings from text, starting from the defaults. Each line is read
/// with [`apply_line`], and the first line that fails stops the load.
pub fn load(text: &str) -> Result<Settings, SettingsError> {
    let mut settings = Settings::default();
    for line in text.lines() {
        apply_line(&mut settings, line)?;
    }
    Ok(settings)
}

/// Applies one line of settings text. Blank lines and lines starting with
/// `#` change nothing.
pub fn apply_line(settings: &mut Settings, line: &str) -> Result<(), SettingsError> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(());
    }
    let (key, value) = line
        .split_once('=')
        .ok_or_else(|| SettingsError::NoEquals(line.to_string()))?;
    let (key, value) = (key.trim(), value.trim());
    match key {
        "workers" => settings.workers = number(key, value, 1, 64)?,
        "timeout" => settings.timeout = number(key, value, 1, 300)?,
        "verbose" => settings.verbose = value.parse()?,
        _ => return Err(SettingsError::UnknownKey(key.to_string())),
    }
    Ok(())
}

/// Reads `value` as the number for `key`, which must be from `min` to `max`.
fn number(key: &str, value: &str, min: u32, max: u32) -> Result<u32, SettingsError> {
    let number: u32 = value.parse()?;
    if number < min || number > max {
        return Err(SettingsError::OutOfRange {
            key: key.to_string(),
            value: number,
            min,
            max,
        });
    }
    Ok(number)
}
