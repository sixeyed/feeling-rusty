mod common;

use common::assert_snapshot;
use l8_energy_bill::{invoice, Bill, Tariff};
use std::time::UNIX_EPOCH;

fn a_bill(units: u64, days: u64) -> Bill {
    Bill {
        account: String::from("WE-10442"),
        issued: UNIX_EPOCH,
        days,
        units,
        tariff: Tariff {
            unit_rate: 25,
            standing_charge: 51,
        },
    }
}

#[test]
fn the_invoice_matches_its_snapshot() {
    assert_snapshot("invoice.txt", &invoice(&a_bill(412, 30)));
}

#[test]
fn the_heading_is_followed_by_a_blank_line() {
    let text = invoice(&a_bill(7, 2));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[..3],
        ["Wainhouse Energy Co-op", "Account WE-10442", ""],
        "the invoice was:\n{text}"
    );
}

#[test]
fn the_energy_line_shows_the_units_and_the_rate() {
    let text = invoice(&a_bill(7, 2));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.get(3),
        Some(&"Energy, 7 kWh at 25p               £1.75"),
        "the invoice was:\n{text}"
    );
}

#[test]
fn the_standing_line_shows_the_days_and_the_rate() {
    let text = invoice(&a_bill(7, 2));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.get(4),
        Some(&"Standing, 2 days at 51p            £1.02"),
        "the invoice was:\n{text}"
    );
}

#[test]
fn the_total_sits_under_a_rule() {
    let text = invoice(&a_bill(7, 2));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[lines.len().saturating_sub(2)..],
        [
            "                              ----------",
            "Total                              £2.77",
        ],
        "the invoice was:\n{text}"
    );
}

#[test]
fn a_large_bill_still_lines_up() {
    let text = invoice(&a_bill(123_456, 365));
    for line in text.lines().skip(3) {
        assert_eq!(
            line.chars().count(),
            40,
            "every line after the heading is 40 characters; the invoice was:\n{text}"
        );
    }
}
