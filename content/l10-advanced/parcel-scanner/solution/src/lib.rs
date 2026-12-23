//! The label reader for the parcel scanners at the Brearley Mill sorting
//! depot. A scanner reads the text off a parcel's label, and `parse_label`
//! turns it into a `Label`; `print_label` writes a label out again for the
//! sticker printer.
//!
//! A label is lines of `key: value`, in any order:
//!
//! ```text
//! tracking: CR482130
//! name: Ada Lovelace
//! street: 12 Mill Lane
//! town: Hebden Bridge
//! postcode: HX7 8AB
//! weight: 1.250kg
//! ```

use std::panic::{self, AssertUnwindSafe};

/// One parcel's label, as the scanner read it. The text fields borrow from
/// the text the label was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label<'a> {
    pub tracking: &'a str,
    pub name: &'a str,
    pub street: &'a str,
    pub town: &'a str,
    pub postcode: &'a str,
    pub weight_grams: u32,
}

/// The six fields of a label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Tracking,
    Name,
    Street,
    Town,
    Postcode,
    Weight,
}

/// Why a label was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelError {
    /// A line that isn't `key: value` with one of the six keys.
    NotAField,
    /// A field with nothing after the colon.
    Empty(Field),
    /// A field that's on the label twice.
    Repeated(Field),
    /// A field that isn't on the label at all.
    Missing(Field),
    /// A tracking number that isn't two capital letters and six digits.
    BadTracking,
    /// A weight that isn't kilograms with three decimal places, like `1.250kg`.
    BadWeight,
}

/// Reads a label. Blank lines are skipped, and spaces around keys and
/// values don't count.
pub fn parse_label(text: &str) -> Result<Label<'_>, LabelError> {
    let mut tracking = None;
    let mut name = None;
    let mut street = None;
    let mut town = None;
    let mut postcode = None;
    let mut weight = None;

    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let (key, value) = line.split_once(':').ok_or(LabelError::NotAField)?;
        let value = value.trim();
        match key.trim() {
            "tracking" => {
                check_tracking(value)?;
                fill(&mut tracking, Field::Tracking, value)?;
            }
            "name" => fill(&mut name, Field::Name, text_field(value, Field::Name)?)?,
            "street" => fill(
                &mut street,
                Field::Street,
                text_field(value, Field::Street)?,
            )?,
            "town" => fill(&mut town, Field::Town, text_field(value, Field::Town)?)?,
            "postcode" => fill(
                &mut postcode,
                Field::Postcode,
                text_field(value, Field::Postcode)?,
            )?,
            "weight" => fill(&mut weight, Field::Weight, parse_weight(value)?)?,
            _ => return Err(LabelError::NotAField),
        }
    }

    Ok(Label {
        tracking: tracking.ok_or(LabelError::Missing(Field::Tracking))?,
        name: name.ok_or(LabelError::Missing(Field::Name))?,
        street: street.ok_or(LabelError::Missing(Field::Street))?,
        town: town.ok_or(LabelError::Missing(Field::Town))?,
        postcode: postcode.ok_or(LabelError::Missing(Field::Postcode))?,
        weight_grams: weight.ok_or(LabelError::Missing(Field::Weight))?,
    })
}

/// Puts `value` in `slot`, unless the label already gave this field.
fn fill<T>(slot: &mut Option<T>, field: Field, value: T) -> Result<(), LabelError> {
    if slot.is_some() {
        return Err(LabelError::Repeated(field));
    }
    *slot = Some(value);
    Ok(())
}

/// A field of free text, which mustn't be empty.
fn text_field(value: &str, field: Field) -> Result<&str, LabelError> {
    if value.is_empty() {
        return Err(LabelError::Empty(field));
    }
    Ok(value)
}

/// Two capital letters and six digits, such as `CR482130`. Every character
/// allowed is ASCII, one byte each, so the check works on bytes and never
/// slices the text between the bytes of one character.
fn check_tracking(tracking: &str) -> Result<(), LabelError> {
    let bytes = tracking.as_bytes();
    if bytes.len() == 8
        && bytes[..2].iter().all(u8::is_ascii_uppercase)
        && bytes[2..].iter().all(u8::is_ascii_digit)
    {
        Ok(())
    } else {
        Err(LabelError::BadTracking)
    }
}

/// Kilograms with exactly three decimal places, then `kg`: `1.250kg` is
/// 1250 grams, and `0.045kg` is 45.
fn parse_weight(text: &str) -> Result<u32, LabelError> {
    let number = text.strip_suffix("kg").ok_or(LabelError::BadWeight)?;
    let (kilos, grams) = number.split_once('.').ok_or(LabelError::BadWeight)?;
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(kilos) || !digits(grams) || grams.len() != 3 {
        return Err(LabelError::BadWeight);
    }
    let kilos: u32 = kilos.parse().map_err(|_| LabelError::BadWeight)?;
    let grams: u32 = grams.parse().map_err(|_| LabelError::BadWeight)?;
    kilos
        .checked_mul(1000)
        .and_then(|weight| weight.checked_add(grams))
        .ok_or(LabelError::BadWeight)
}

/// Writes a label out in the form `parse_label` reads.
pub fn print_label(label: &Label<'_>) -> String {
    format!(
        "tracking: {}\nname: {}\nstreet: {}\ntown: {}\npostcode: {}\nweight: {}.{:03}kg\n",
        label.tracking,
        label.name,
        label.street,
        label.town,
        label.postcode,
        label.weight_grams / 1000,
        label.weight_grams % 1000,
    )
}

/// The fuzz target: hands `data` to `parse` as text. It never panics
/// itself, whatever the bytes are: bytes that aren't UTF-8 can't be a
/// label, so they never reach the parser.
pub fn fuzz_one(data: &[u8], parse: impl Fn(&str)) {
    if let Ok(text) = std::str::from_utf8(data) {
        parse(text);
    }
}

/// Runs `target` on each input in turn, and returns the first input it
/// panics on, or `None` if it never does.
pub fn first_crash(
    inputs: impl IntoIterator<Item = Vec<u8>>,
    target: impl Fn(&[u8]),
) -> Option<Vec<u8>> {
    inputs
        .into_iter()
        .find(|input| panic::catch_unwind(AssertUnwindSafe(|| target(input))).is_err())
}

/// The round-trip property: if `data` is a label `parse` reads, then what
/// `print` writes for it reads back as the same label. Panics if it
/// doesn't, so `first_crash` can find the input.
pub fn round_trip(
    data: &[u8],
    parse: impl Fn(&str) -> Result<Label<'_>, LabelError>,
    print: impl Fn(&Label<'_>) -> String,
) {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(label) = parse(text) else {
        return;
    };
    let printed = print(&label);
    match parse(&printed) {
        Ok(again) => assert_eq!(again, label, "printed as {printed:?}"),
        Err(error) => panic!("{printed:?} doesn't read back: {error:?}"),
    }
}
