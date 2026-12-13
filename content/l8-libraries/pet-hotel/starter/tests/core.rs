//! Core: what a night and a stay cost. These pass on the starter and must keep
//! passing while you move the lint attributes into `Cargo.toml`.

use l8_pet_hotel as hotel;
use l8_pet_hotel::{Guest, Species};

fn guest(name: &str, species: Species, weight_kg: u8) -> Guest {
    Guest {
        name: String::from(name),
        species,
        weight_kg,
        vaccinated: true,
        neutered: false,
        microchipped: true,
        insured: false,
    }
}

#[test]
fn small_dogs_up_to_9_kg_are_26_pounds_a_night() {
    assert_eq!(hotel::nightly_rate(&guest("Pip", Species::Dog, 3)), 2600);
    assert_eq!(hotel::nightly_rate(&guest("Rolo", Species::Dog, 9)), 2600);
}

#[test]
fn medium_dogs_from_10_to_25_kg_are_32_pounds_a_night() {
    assert_eq!(
        hotel::nightly_rate(&guest("Bramble", Species::Dog, 10)),
        3200
    );
    assert_eq!(
        hotel::nightly_rate(&guest("Juniper", Species::Dog, 25)),
        3200
    );
}

#[test]
fn large_dogs_over_25_kg_are_38_pounds_a_night() {
    assert_eq!(
        hotel::nightly_rate(&guest("Hector", Species::Dog, 26)),
        3800
    );
    assert_eq!(hotel::nightly_rate(&guest("Atlas", Species::Dog, 70)), 3800);
}

#[test]
fn cats_and_rabbits_cost_the_same_whatever_they_weigh() {
    assert_eq!(
        hotel::nightly_rate(&guest("Mittens", Species::Cat, 3)),
        1900
    );
    assert_eq!(
        hotel::nightly_rate(&guest("Bagheera", Species::Cat, 9)),
        1900
    );
    assert_eq!(
        hotel::nightly_rate(&guest("Clover", Species::Rabbit, 2)),
        1400
    );
}

#[test]
fn a_stay_costs_the_nightly_rate_for_each_night() {
    let bramble = guest("Bramble", Species::Dog, 18);
    assert_eq!(hotel::stay_cost(&bramble, 1), 3200);
    assert_eq!(hotel::stay_cost(&bramble, 7), 22400);
    assert_eq!(
        hotel::stay_cost(&guest("Clover", Species::Rabbit, 2), 28),
        39200
    );
}
