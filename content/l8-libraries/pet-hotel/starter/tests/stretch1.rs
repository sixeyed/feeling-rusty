//! Stretch 1: the rules for checking a guest in, which must keep working
//! while you fix what the pedantic lints find.

use l8_pet_hotel as hotel;
use l8_pet_hotel::{Guest, Refusal, Species};

fn guest(name: &str, species: Species) -> Guest {
    Guest {
        name: String::from(name),
        species,
        weight_kg: 4,
        vaccinated: true,
        neutered: true,
        microchipped: true,
        insured: true,
    }
}

#[test]
fn a_guest_with_no_name_is_refused() {
    for name in ["", "   "] {
        assert_eq!(
            hotel::check_in(&guest(name, Species::Cat), 3, 1),
            Err(Refusal::NoName),
            "a guest named {name:?}"
        );
    }
}

#[test]
fn a_guest_whose_vaccinations_are_not_up_to_date_is_refused() {
    let mittens = Guest {
        vaccinated: false,
        ..guest("Mittens", Species::Cat)
    };
    assert_eq!(hotel::check_in(&mittens, 3, 1), Err(Refusal::NotVaccinated));
}

#[test]
fn a_dog_needs_a_microchip_and_a_cat_or_rabbit_does_not() {
    let unchipped = |name, species| Guest {
        microchipped: false,
        ..guest(name, species)
    };
    assert_eq!(
        hotel::check_in(&unchipped("Rolo", Species::Dog), 3, 1),
        Err(Refusal::NotMicrochipped)
    );
    assert!(hotel::check_in(&unchipped("Mittens", Species::Cat), 3, 1).is_ok());
    assert!(hotel::check_in(&unchipped("Clover", Species::Rabbit), 3, 1).is_ok());
}

#[test]
fn a_stay_is_one_to_twenty_eight_nights() {
    let clover = guest("Clover", Species::Rabbit);
    assert_eq!(hotel::check_in(&clover, 0, 1), Err(Refusal::StayTooLong));
    assert_eq!(hotel::check_in(&clover, 29, 1), Err(Refusal::StayTooLong));
    assert!(hotel::check_in(&clover, 1, 1).is_ok());
    assert!(hotel::check_in(&clover, 28, 1).is_ok());
}

#[test]
fn the_first_rule_a_guest_breaks_is_the_one_reported() {
    let nobody = Guest {
        vaccinated: false,
        microchipped: false,
        ..guest(" ", Species::Dog)
    };
    assert_eq!(hotel::check_in(&nobody, 40, 1), Err(Refusal::NoName));
    let rolo = Guest {
        microchipped: false,
        ..guest("Rolo", Species::Dog)
    };
    assert_eq!(hotel::check_in(&rolo, 40, 1), Err(Refusal::NotMicrochipped));
}
