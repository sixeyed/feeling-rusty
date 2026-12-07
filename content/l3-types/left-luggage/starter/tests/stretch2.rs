use l3_left_luggage::stretch2::{claim, Ticket};
use l3_left_luggage::Suitcase;

fn suitcase(owner: &str, weight_kg: u32) -> Suitcase {
    Suitcase {
        weight_kg,
        owner: owner.to_string(),
    }
}

/// Three tickets at the counter, numbered 101 to 103.
fn counter() -> Vec<Ticket<u32, Suitcase>> {
    vec![
        Ticket::new(101, suitcase("Asha", 18)),
        Ticket::new(102, suitcase("Ben", 23)),
        Ticket::new(103, suitcase("Chidi", 9)),
    ]
}

#[test]
fn a_ticket_has_a_code_and_an_item() {
    let ticket: Ticket<u32, Suitcase> = Ticket::new(101, suitcase("Asha", 18));
    assert_eq!(ticket.code(), &101);
    assert_eq!(ticket.item(), &suitcase("Asha", 18));
}

#[test]
fn into_parts_gives_the_code_then_the_item() {
    let ticket = Ticket::new(101, suitcase("Asha", 18));
    let (code, item) = ticket.into_parts();
    assert_eq!(code, 101);
    assert_eq!(item, suitcase("Asha", 18));
}

#[test]
fn into_parts_keeps_the_order_when_both_halves_are_strings() {
    let ticket: Ticket<String, String> = Ticket::new(String::from("BLUE-7"), String::from("cello"));
    let (code, item) = ticket.into_parts();
    assert_eq!(code, "BLUE-7");
    assert_eq!(item, "cello");
}

#[test]
fn relabel_can_change_the_type_of_the_code() {
    let old: Ticket<u32, Suitcase> = Ticket::new(101, suitcase("Asha", 18));
    let new: Ticket<String, Suitcase> = old.relabel(String::from("LL-0101"));
    assert_eq!(new.code(), "LL-0101");
    assert_eq!(new.item(), &suitcase("Asha", 18));
}

#[test]
fn claim_hands_over_the_item_and_removes_its_ticket() {
    let mut tickets = counter();
    assert_eq!(claim(&mut tickets, &102), Some(suitcase("Ben", 23)));
    assert_eq!(
        tickets,
        vec![
            Ticket::new(101, suitcase("Asha", 18)),
            Ticket::new(103, suitcase("Chidi", 9)),
        ]
    );
}

#[test]
fn claim_with_an_unknown_code_changes_nothing() {
    let mut tickets = counter();
    assert_eq!(claim(&mut tickets, &999), None);
    assert_eq!(tickets, counter());
    assert_eq!(claim(&mut tickets, &103), Some(suitcase("Chidi", 9)));
    assert_eq!(claim(&mut tickets, &103), None);
}

#[test]
fn claim_works_with_text_codes_and_any_item() {
    let mut tickets: Vec<Ticket<String, String>> = vec![
        Ticket::new(String::from("RED-1"), String::from("skis")),
        Ticket::new(String::from("RED-2"), String::from("surfboard")),
    ];
    assert_eq!(
        claim(&mut tickets, &String::from("RED-2")),
        Some(String::from("surfboard"))
    );
    assert_eq!(tickets.len(), 1);
}
