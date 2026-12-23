use std::fmt;

use l10_name_badge::Badge;

#[derive(Badge)]
struct Speaker {
    name: String,
    talk: String,
}

#[derive(Badge)]
struct Attendee {
    name: &'static str,
    day: u8,
    vegetarian: bool,
}

/// How someone would like to be addressed, shown in words.
enum Pronouns {
    SheHer,
    TheyThem,
}

impl fmt::Display for Pronouns {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Pronouns::SheHer => write!(f, "she/her"),
            Pronouns::TheyThem => write!(f, "they/them"),
        }
    }
}

#[derive(Badge)]
struct Panellist {
    name: String,
    pronouns: Pronouns,
}

#[derive(Badge)]
struct DayVisitor<'a> {
    name: &'a str,
    day: u8,
}

#[derive(Badge)]
struct Exhibitor<T: fmt::Display> {
    company: String,
    stand: T,
}

#[derive(Badge)]
struct Sponsor<T>
where
    T: fmt::Display,
{
    tier: T,
}

#[derive(Badge)]
struct Steward;

#[test]
fn each_field_gets_a_line_in_the_order_it_is_declared() {
    let speaker = Speaker {
        name: "Ada Okafor".to_string(),
        talk: "Borrowing without tears".to_string(),
    };
    assert_eq!(
        speaker.badge(),
        "SPEAKER\nname: Ada Okafor\ntalk: Borrowing without tears"
    );
}

#[test]
fn values_are_shown_with_display() {
    let attendee = Attendee {
        name: "Sam Reyes",
        day: 2,
        vegetarian: true,
    };
    assert_eq!(
        attendee.badge(),
        "ATTENDEE\nname: Sam Reyes\nday: 2\nvegetarian: true"
    );
}

#[test]
fn a_field_of_your_own_type_uses_its_display() {
    let first = Panellist {
        name: "Jo Park".to_string(),
        pronouns: Pronouns::TheyThem,
    };
    let second = Panellist {
        name: "Mei Lin".to_string(),
        pronouns: Pronouns::SheHer,
    };
    assert_eq!(
        first.badge(),
        "PANELLIST\nname: Jo Park\npronouns: they/them"
    );
    assert_eq!(
        second.badge(),
        "PANELLIST\nname: Mei Lin\npronouns: she/her"
    );
}

#[test]
fn a_struct_that_borrows_gets_its_lifetime_in_the_impl() {
    let name = String::from("Priya Shah");
    let visitor = DayVisitor {
        name: &name,
        day: 3,
    };
    assert_eq!(visitor.badge(), "DAY VISITOR\nname: Priya Shah\nday: 3");
}

#[test]
fn type_parameters_keep_their_bounds() {
    let numbered = Exhibitor {
        company: "Crab Tools".to_string(),
        stand: 14,
    };
    let lettered = Exhibitor {
        company: "Oxide Books".to_string(),
        stand: "B",
    };
    let sponsor = Sponsor { tier: "Gold" };
    assert_eq!(
        numbered.badge(),
        "EXHIBITOR\ncompany: Crab Tools\nstand: 14"
    );
    assert_eq!(
        lettered.badge(),
        "EXHIBITOR\ncompany: Oxide Books\nstand: B"
    );
    assert_eq!(sponsor.badge(), "SPONSOR\ntier: Gold");
}

#[test]
fn a_struct_without_fields_is_still_just_the_title() {
    assert_eq!(Steward.badge(), "STEWARD");
}
