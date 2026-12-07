use std::fmt;

use l4_hire_shop::{invoice, Drill, Hire, Ladder, Van};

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
fn a_ladder_displays_its_length() {
    assert_eq!(Ladder { length_m: 4 }.to_string(), "4 m ladder");
    assert_eq!(format!("{}", Ladder { length_m: 10 }), "10 m ladder");
}

#[test]
fn a_drill_displays_whether_it_is_a_hammer_drill() {
    assert_eq!(Drill { hammer: false }.to_string(), "drill");
    assert_eq!(Drill { hammer: true }.to_string(), "hammer drill");
}

#[test]
fn a_van_displays_its_seats() {
    assert_eq!(Van { seats: 3 }.to_string(), "3-seat van");
}

#[test]
fn an_invoice_line_names_the_item_the_days_and_the_price() {
    assert_eq!(
        invoice(&Ladder { length_m: 4 }, 3),
        "4 m ladder for 3 days: £36"
    );
    assert_eq!(
        invoice(&Drill { hammer: true }, 9),
        "hammer drill for 9 days: £98"
    );
}

#[test]
fn a_one_day_invoice_says_day_not_days() {
    assert_eq!(invoice(&Drill { hammer: false }, 1), "drill for 1 day: £9");
}

#[test]
fn a_van_invoice_uses_the_van_price() {
    assert_eq!(invoice(&Van { seats: 3 }, 7), "3-seat van for 7 days: £340");
}

#[test]
fn any_type_that_can_be_hired_and_displayed_can_be_invoiced() {
    assert_eq!(
        invoice(&Sander { rate: 6 }, 8),
        "floor sander for 8 days: £36"
    );
}
