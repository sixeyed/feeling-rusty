//! Bookings for Tailwind Lodge, a hotel for dogs, cats and rabbits.
//!
//! The front desk uses this crate to price a stay, check a guest in, and
//! keep an eye on the kennel heating. Prices are in pence.

#![deny(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc)]

use std::ffi::c_int;
use std::fmt;

extern "C" {
    /// The C library's absolute value, which the heating code has used since
    /// the lodge's old system was written in C.
    fn abs(n: c_int) -> c_int;
}

/// The kinds of animal the lodge takes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Species {
    /// A dog, priced by its weight.
    Dog,
    /// A cat.
    Cat,
    /// A rabbit.
    Rabbit,
}

/// A guest, with the owner's answers from the booking form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    /// The guest's name, as the owner wrote it.
    pub name: String,
    /// What kind of animal the guest is.
    pub species: Species,
    /// The guest's weight, in whole kilograms.
    pub weight_kg: u8,
    /// Whether the guest's vaccinations are up to date.
    pub vaccinated: bool,
    /// Whether the guest is neutered.
    pub neutered: bool,
    /// Whether the guest has a microchip.
    pub microchipped: bool,
    /// Whether the owner has pet insurance for the guest.
    pub insured: bool,
}

/// Why the lodge can't take a guest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The booking form has no name on it.
    NoName,
    /// The guest's vaccinations aren't up to date.
    NotVaccinated,
    /// The guest is a dog without a microchip, which the law requires.
    NotMicrochipped,
    /// The stay isn't between 1 and 28 nights.
    StayTooLong,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self {
            Refusal::NoName => "the booking form has no name on it",
            Refusal::NotVaccinated => "vaccinations aren't up to date",
            Refusal::NotMicrochipped => "dogs must be microchipped",
            Refusal::StayTooLong => "a stay is 1 to 28 nights",
        };
        f.write_str(reason)
    }
}

/// The price of one night for `guest`, in pence.
///
/// A dog's price goes by its weight: up to 9 kg is small, 10 to 25 kg is
/// medium, and anything heavier is large.
#[allow(clippy::manual_range_contains)]
pub fn nightly_rate(guest: &Guest) -> u32 {
    let rate = match guest.species {
        Species::Dog => {
            let kg = guest.weight_kg;
            if kg >= 10 && kg <= 25 {
                3200
            } else if kg < 10 {
                2600
            } else {
                3800
            }
        }
        Species::Cat => 1900,
        Species::Rabbit => 1400,
    };
    dbg!(rate)
}

/// The price of a stay of `nights` nights for `guest`, in pence: the
/// nightly_rate for each night.
pub fn stay_cost(guest: &Guest, nights: u8) -> u32 {
    nights as u32 * nightly_rate(guest)
}

/// Checks `guest` in for a stay of `nights` nights, as booking number
/// `number`, and returns the booking's reference.
///
/// A reference is the species' letter, the booking number in four digits,
/// and the first letter of the guest's name in capitals: `D0042R` for Rex
/// the dog, booking 42.
///
/// # Errors
///
/// Returns the first of these that applies: [`Refusal::NoName`] if the name
/// is empty or only spaces, [`Refusal::NotVaccinated`],
/// [`Refusal::NotMicrochipped`] for a dog without a chip, and
/// [`Refusal::StayTooLong`] if `nights` isn't between 1 and 28.
#[allow(clippy::manual_range_contains)]
pub fn check_in(guest: &Guest, nights: u8, number: u32) -> Result<String, Refusal> {
    let name = guest.name.trim();
    if name.is_empty() {
        return Err(Refusal::NoName);
    }
    if !guest.vaccinated {
        return Err(Refusal::NotVaccinated);
    }
    if guest.species == Species::Dog && !guest.microchipped {
        return Err(Refusal::NotMicrochipped);
    }
    if nights < 1 || nights > 28 {
        return Err(Refusal::StayTooLong);
    }
    println!("Checked in {name} for {nights} nights");
    Ok(gen(guest.species, number, name))
}

/// Makes a booking reference. `name` must not be empty.
fn gen(species: Species, number: u32, name: &str) -> String {
    let letter = match species {
        Species::Dog => 'D',
        Species::Cat => 'C',
        Species::Rabbit => 'R',
    };
    let initial = name.chars().next().unwrap().to_ascii_uppercase();
    format!("{}{:04}{}", letter, number, initial)
}

/// Whether a kennel's temperature, `reading_c`, is more than three degrees
/// from its `target_c`, either way.
#[allow(unsafe_code)]
pub fn temperature_alarm(reading_c: i8, target_c: i8) -> bool {
    // SAFETY: C's abs is defined for every int except the most negative, and
    // the difference of two i8s is between -255 and 255.
    let off_by = unsafe { abs(c_int::from(reading_c) - c_int::from(target_c)) };
    off_by > 3
}
