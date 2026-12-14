//! Stretch 3: the kennel heating alarm and booking references, which must keep
//! working on the 2024 edition.

use l8_pet_hotel as hotel;
use l8_pet_hotel::{Guest, Species};

#[test]
fn the_alarm_stays_quiet_within_three_degrees_of_the_target() {
    for reading in 18..=24 {
        assert!(
            !hotel::temperature_alarm(reading, 21),
            "{reading} degrees against a target of 21"
        );
    }
}

#[test]
fn the_alarm_sounds_when_a_kennel_is_too_warm() {
    assert!(hotel::temperature_alarm(25, 21));
    assert!(hotel::temperature_alarm(40, 18));
}

#[test]
fn the_alarm_sounds_when_a_kennel_is_too_cold() {
    assert!(hotel::temperature_alarm(17, 21));
    assert!(hotel::temperature_alarm(-5, 20));
}

#[test]
fn the_alarm_copes_with_the_coldest_and_warmest_readings() {
    assert!(hotel::temperature_alarm(i8::MIN, i8::MAX));
    assert!(hotel::temperature_alarm(i8::MAX, i8::MIN));
    assert!(!hotel::temperature_alarm(i8::MIN, i8::MIN));
}

#[test]
fn check_in_still_makes_references() {
    let biscuit = Guest {
        name: String::from("Biscuit"),
        species: Species::Rabbit,
        weight_kg: 2,
        vaccinated: true,
        neutered: true,
        microchipped: false,
        insured: false,
    };
    assert_eq!(
        hotel::check_in(&biscuit, 6, 9999),
        Ok(String::from("R9999B"))
    );
}
