use l3_left_luggage::stretch2::Ticket;
use l3_left_luggage::stretch3::{claim_by_code, day_rate, ticket_number, weight_in, DeskError};
use l3_left_luggage::{Locker, Suitcase};

fn suitcase(owner: &str, weight_kg: u32) -> Suitcase {
    Suitcase {
        weight_kg,
        owner: owner.to_string(),
    }
}

fn locker_with(case: Suitcase) -> Locker<Suitcase> {
    let mut locker = Locker::new(1);
    locker.store(case).unwrap();
    locker
}

#[test]
fn weight_in_reads_the_suitcase_weight() {
    assert_eq!(weight_in(&locker_with(suitcase("Asha", 18))), Some(18));
    assert_eq!(weight_in(&Locker::new(2)), None);
}

#[test]
fn day_rate_depends_on_the_weight() {
    assert_eq!(day_rate(&locker_with(suitcase("Asha", 18))), 5);
    assert_eq!(day_rate(&locker_with(suitcase("Ben", 20))), 5);
    assert_eq!(day_rate(&locker_with(suitcase("Chidi", 21))), 8);
    assert_eq!(day_rate(&Locker::new(2)), 2);
}

#[test]
fn ticket_number_reads_codes_like_ll_42() {
    assert_eq!(ticket_number("LL-42"), Some(42));
    assert_eq!(ticket_number("LL-0101"), Some(101));
    assert_eq!(ticket_number("42"), None);
    assert_eq!(ticket_number("LL-"), None);
    assert_eq!(ticket_number("LL-forty"), None);
}

#[test]
fn claim_by_code_hands_over_the_suitcase() {
    let mut tickets = vec![
        Ticket::new(41, suitcase("Asha", 18)),
        Ticket::new(42, suitcase("Ben", 23)),
    ];
    assert_eq!(
        claim_by_code(&mut tickets, "LL-42"),
        Ok(suitcase("Ben", 23))
    );
    assert_eq!(tickets.len(), 1);
}

#[test]
fn claim_by_code_says_what_went_wrong() {
    let mut tickets = vec![Ticket::new(41, suitcase("Asha", 18))];
    assert_eq!(
        claim_by_code(&mut tickets, "41"),
        Err(DeskError::BadCode(String::from("41")))
    );
    assert_eq!(
        claim_by_code(&mut tickets, "LL-43"),
        Err(DeskError::NoSuchTicket(43))
    );
    assert_eq!(tickets.len(), 1);
}

#[test]
fn stretch3_rs_has_no_match_left() {
    let source = include_str!("../src/stretch3.rs");
    for line in source.lines() {
        let code = line.trim();
        if code.starts_with("//") {
            continue;
        }
        assert!(
            !code.contains("match "),
            "src/stretch3.rs still has a match: {code}"
        );
    }
}
