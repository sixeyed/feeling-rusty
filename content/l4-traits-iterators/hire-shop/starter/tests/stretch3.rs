use std::fmt;

use l4_hire_shop::{dearer, Drill, Fleet, Hire, Ladder, Van};

/// A tool the shop added later, with its own name.
struct Sander {
    rate: u32,
}

impl Hire for Sander {
    fn daily_rate(&self) -> u32 {
        self.rate
    }
}

impl fmt::Display for Sander {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "floor sander")
    }
}

#[test]
fn dearer_names_the_item_that_costs_more_for_the_days() {
    assert_eq!(
        dearer(&Ladder { length_m: 4 }, &Drill { hammer: true }, 3),
        "hammer drill"
    );
    assert_eq!(
        dearer(&Drill { hammer: false }, &Ladder { length_m: 7 }, 2),
        "7 m ladder"
    );
}

#[test]
fn dearer_compares_quotes_not_daily_rates() {
    // The sander costs more a day, but over a week it gets the weekly deal.
    // The van doesn't, and pays insurance on top.
    let sander = Sander { rate: 60 };
    let van = Van { seats: 3 };
    assert_eq!(dearer(&sander, &van, 2), "floor sander");
    assert_eq!(dearer(&sander, &van, 7), "3-seat van");
}

#[test]
fn a_tie_goes_to_the_first() {
    assert_eq!(
        dearer(&Ladder { length_m: 2 }, &Ladder { length_m: 3 }, 5),
        "2 m ladder"
    );
}

#[test]
fn a_fleet_quotes_for_every_item_in_it() {
    let mut ladders = Fleet::new();
    ladders.add(Ladder { length_m: 3 });
    ladders.add(Ladder { length_m: 5 });
    ladders.add(Ladder { length_m: 8 });
    assert_eq!(ladders.count(), 3);
    assert_eq!(ladders.total_quote(2), 76);
    assert_eq!(ladders.total_quote(7), 190);
}

#[test]
fn a_fleet_of_vans_uses_the_van_price() {
    let mut vans = Fleet::new();
    vans.add(Van { seats: 3 });
    vans.add(Van { seats: 6 });
    assert_eq!(vans.total_quote(7), 340 + 445);
}

#[test]
fn the_cheapest_is_the_lowest_daily_rate_and_a_tie_goes_to_the_first_added() {
    let mut ladders = Fleet::new();
    ladders.add(Ladder { length_m: 5 });
    ladders.add(Ladder { length_m: 3 });
    ladders.add(Ladder { length_m: 2 });
    assert_eq!(ladders.cheapest(), Some(&Ladder { length_m: 3 }));

    let empty: Fleet<Van> = Fleet::new();
    assert_eq!(empty.cheapest(), None);
}

#[test]
fn a_fleet_can_hold_things_that_cannot_be_hired() {
    let mut names = Fleet::new();
    names.add(String::from("Ladder rack"));
    names.add(String::from("Spare keys"));
    assert_eq!(names.count(), 2);
}
