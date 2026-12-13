//! The tide gauge on Merrow Point pier writes down the height of the water
//! every so often, one reading to a line. This crate reads those lines and
//! writes a report on them.
//!
//! Nothing here touches the process's own input, output or environment: the
//! readers, writers, arguments and environment lookup are all passed in, and
//! `src/main.rs` passes the real ones.

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

/// One line from the gauge: the time it was taken, such as `06:15`, and the
/// height of the water in metres above chart datum.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub time: String,
    pub metres: f64,
}

/// Reads the gauge's readings, one to a line, in order. Blank lines and lines
/// that start with `#` are skipped. A line that isn't a time and a height is an
/// `InvalidData` error naming its line number, and reading stops there.
pub fn read_readings(input: impl BufRead) -> io::Result<Vec<Reading>> {
    let mut readings = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line = line?;
        let text = line.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let reading = parse_reading(text).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "line {}: expected a time and a height in metres, found \"{text}\"",
                    index + 1
                ),
            )
        })?;
        readings.push(reading);
    }
    Ok(readings)
}

/// A time and a height, separated by whitespace, and nothing else.
fn parse_reading(text: &str) -> Option<Reading> {
    let mut fields = text.split_whitespace();
    let time = fields.next()?;
    let metres = fields.next()?.parse().ok()?;
    if fields.next().is_some() {
        return None;
    }
    Some(Reading {
        time: time.to_string(),
        metres,
    })
}

/// The units a report gives heights in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units {
    Metres,
    Feet,
}

impl Units {
    /// A height in metres, in these units.
    fn convert(self, metres: f64) -> f64 {
        match self {
            Units::Metres => metres,
            Units::Feet => metres / 0.3048,
        }
    }

    /// The short name the report puts after a height.
    fn symbol(self) -> &'static str {
        match self {
            Units::Metres => "m",
            Units::Feet => "ft",
        }
    }
}

/// Writes a report on the readings to `out`, with heights in `units`, and
/// flushes it, so everything has been passed on by the time this returns.
pub fn write_report(readings: &[Reading], units: Units, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "Readings: {}", readings.len())?;
    if let (Some(high), Some(low)) = (highest(readings), lowest(readings)) {
        let symbol = units.symbol();
        let high_height = units.convert(high.metres);
        let low_height = units.convert(low.metres);
        writeln!(
            out,
            "High water: {high_height:.2} {symbol} at {}",
            high.time
        )?;
        writeln!(out, "Low water: {low_height:.2} {symbol} at {}", low.time)?;
        writeln!(out, "Range: {:.2} {symbol}", high_height - low_height)?;
    }
    out.flush()
}

/// The first of the highest readings.
fn highest(readings: &[Reading]) -> Option<&Reading> {
    readings.iter().reduce(|best, next| {
        if next.metres > best.metres {
            next
        } else {
            best
        }
    })
}

/// The first of the lowest readings.
fn lowest(readings: &[Reading]) -> Option<&Reading> {
    readings.iter().reduce(|best, next| {
        if next.metres < best.metres {
            next
        } else {
            best
        }
    })
}

/// Writes the report to a new file at `path`, replacing any file already
/// there.
pub fn save_report(readings: &[Reading], units: Units, path: &Path) -> io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    write_report(readings, units, &mut file)
}

/// What the program says when its arguments aren't what it needs.
const USAGE: &str = "usage: tide-gauge <readings file, or - for stdin> [report folder]";

/// The program, with no environment: as `run_with`, with `GAUGE_UNITS` unset.
pub fn run(
    args: impl Iterator<Item = String>,
    stdin: impl BufRead,
    stdout: &mut impl Write,
) -> io::Result<()> {
    run_with(args, stdin, stdout, |_| None)
}

/// The program. `args` are the arguments as the operating system gives them,
/// the program's own name first. The next is a readings file, or `-` to read
/// standard input, and an optional one after it is a folder to save the
/// report in; without it, the report goes to `stdout`. Heights are in the
/// units `GAUGE_UNITS` names, asked of `lookup`.
pub fn run_with(
    args: impl Iterator<Item = String>,
    stdin: impl BufRead,
    stdout: &mut impl Write,
    lookup: impl Fn(&str) -> Option<String>,
) -> io::Result<()> {
    let args: Vec<String> = args.skip(1).collect();
    let (input, folder) = match args.as_slice() {
        [input] => (input, None),
        [input, folder] => (input, Some(Path::new(folder))),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
    };
    let units = units(lookup)?;
    let readings = if input == "-" {
        read_readings(stdin)?
    } else {
        let file = File::open(input)
            .map_err(|error| io::Error::new(error.kind(), format!("{input}: {error}")))?;
        read_readings(BufReader::new(file))?
    };
    match folder {
        Some(folder) => {
            let path = report_path(input, folder);
            save_report(&readings, units, &path)?;
            writeln!(stdout, "Saved {}", path.display())?;
            stdout.flush()
        }
        None => write_report(&readings, units, stdout),
    }
}

/// The units `GAUGE_UNITS` asks for: `metres` or `feet`, and metres when it
/// isn't set. Any other value is an `InvalidInput` error.
pub fn units(lookup: impl Fn(&str) -> Option<String>) -> io::Result<Units> {
    match lookup("GAUGE_UNITS").as_deref() {
        None | Some("metres") => Ok(Units::Metres),
        Some("feet") => Ok(Units::Feet),
        Some(other) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("GAUGE_UNITS must be metres or feet, not \"{other}\""),
        )),
    }
}

/// Where the report on `input` goes in `folder`: the input's file name
/// without its extension, then `.report`. Standard input, `-`, is `stdin`,
/// and an input with no file name is `readings`.
pub fn report_path(input: &str, folder: &Path) -> PathBuf {
    let mut name = if input == "-" {
        "stdin".into()
    } else {
        Path::new(input)
            .file_stem()
            .unwrap_or("readings".as_ref())
            .to_os_string()
    };
    name.push(".report");
    folder.join(name)
}
