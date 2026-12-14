//! The front desk's morning run: check in today's guests, and print each
//! one's booking reference and the cost of the stay.
//!
//! Run it with `cargo run --example front_desk`.

#![expect(
    clippy::print_stdout,
    reason = "an example shows what it did on the terminal"
)]

use l8_pet_hotel as hotel;
use l8_pet_hotel::{Guest, Species};

fn main() {
    // Print a backtrace if anything below panics.
    // SAFETY: this is the first line of main, before any other thread has
    // started, so nothing else can be reading the environment.
    #[expect(
        unsafe_code,
        reason = "setting a variable is unsafe from the 2024 edition"
    )]
    unsafe {
        std::env::set_var("RUST_BACKTRACE", "1");
    }

    let guests = [
        Guest {
            name: String::from("Rex"),
            species: Species::Dog,
            weight_kg: 31,
            vaccinated: true,
            neutered: true,
            microchipped: true,
            insured: false,
        },
        Guest {
            name: String::from("Tabitha"),
            species: Species::Cat,
            weight_kg: 4,
            vaccinated: false,
            neutered: true,
            microchipped: true,
            insured: true,
        },
    ];
    for (number, guest) in (101..).zip(&guests) {
        match hotel::check_in(guest, 3, number) {
            Ok(reference) => {
                let pence = hotel::stay_cost(guest, 3);
                println!(
                    "{}: {reference}, £{}.{:02} for 3 nights",
                    guest.name,
                    pence / 100,
                    pence % 100
                );
            }
            Err(refusal) => println!("{}: refused, {refusal}", guest.name),
        }
    }
}
