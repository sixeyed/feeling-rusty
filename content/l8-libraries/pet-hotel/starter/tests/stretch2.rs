//! Stretch 2: booking references, which must come out the same once the
//! library stops printing and unwrapping.

use l8_pet_hotel as hotel;
use l8_pet_hotel::{Guest, Refusal, Species};

fn guest(name: &str, species: Species) -> Guest {
    Guest {
        name: String::from(name),
        species,
        weight_kg: 12,
        vaccinated: true,
        neutered: false,
        microchipped: true,
        insured: false,
    }
}

#[test]
fn a_reference_is_the_species_letter_the_number_and_an_initial() {
    assert_eq!(
        hotel::check_in(&guest("Rex", Species::Dog), 3, 42),
        Ok(String::from("D0042R"))
    );
    assert_eq!(
        hotel::check_in(&guest("Tabitha", Species::Cat), 1, 7),
        Ok(String::from("C0007T"))
    );
}

#[test]
fn a_booking_number_longer_than_four_digits_is_kept_whole() {
    assert_eq!(
        hotel::check_in(&guest("Clover", Species::Rabbit), 2, 12345),
        Ok(String::from("R12345C"))
    );
}

#[test]
fn the_initial_is_a_capital_even_when_the_name_is_not() {
    assert_eq!(
        hotel::check_in(&guest("biscuit", Species::Rabbit), 5, 3),
        Ok(String::from("R0003B"))
    );
}

#[test]
fn spaces_around_the_name_are_ignored() {
    assert_eq!(
        hotel::check_in(&guest("  luna ", Species::Cat), 4, 5),
        Ok(String::from("C0005L"))
    );
}

#[test]
fn a_refusal_reads_as_a_reason() {
    assert_eq!(
        Refusal::NotVaccinated.to_string(),
        "vaccinations aren't up to date"
    );
    assert_eq!(Refusal::StayTooLong.to_string(), "a stay is 1 to 28 nights");
}
