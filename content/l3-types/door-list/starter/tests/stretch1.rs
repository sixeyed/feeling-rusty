use l3_door_list::stretch1::{seating_report, Table};

#[test]
fn tables_are_listed_lowest_number_first() {
    let seats = [
        ("Gus", Table(7)),
        ("Asha", Table(1)),
        ("Kit", Table(11)),
        ("Dee", Table(4)),
        ("Ben", Table(2)),
        ("Jo", Table(10)),
        ("Fern", Table(6)),
        ("Lou", Table(12)),
        ("Cal", Table(3)),
        ("Hal", Table(8)),
        ("Eve", Table(5)),
        ("Ivy", Table(9)),
    ];
    assert_eq!(
        seating_report(&seats),
        [
            "Table 1: Asha",
            "Table 2: Ben",
            "Table 3: Cal",
            "Table 4: Dee",
            "Table 5: Eve",
            "Table 6: Fern",
            "Table 7: Gus",
            "Table 8: Hal",
            "Table 9: Ivy",
            "Table 10: Jo",
            "Table 11: Kit",
            "Table 12: Lou",
        ]
    );
}

#[test]
fn table_numbers_are_ordered_as_numbers_not_as_text() {
    let seats = [
        ("Asha", Table(20)),
        ("Ben", Table(3)),
        ("Cal", Table(100)),
        ("Dee", Table(1)),
        ("Eve", Table(12)),
        ("Fern", Table(2)),
        ("Gus", Table(30)),
        ("Hal", Table(10)),
        ("Ivy", Table(9)),
        ("Jo", Table(21)),
    ];
    assert_eq!(
        seating_report(&seats),
        [
            "Table 1: Dee",
            "Table 2: Fern",
            "Table 3: Ben",
            "Table 9: Ivy",
            "Table 10: Hal",
            "Table 12: Eve",
            "Table 20: Asha",
            "Table 21: Jo",
            "Table 30: Gus",
            "Table 100: Cal",
        ]
    );
}

#[test]
fn guests_at_the_same_table_share_a_line_in_seating_order() {
    let seats = [
        ("Asha", Table(5)),
        ("Ben", Table(2)),
        ("Cal", Table(5)),
        ("Dee", Table(9)),
        ("Eve", Table(1)),
        ("Fern", Table(2)),
        ("Gus", Table(7)),
        ("Hal", Table(5)),
        ("Ivy", Table(3)),
        ("Jo", Table(8)),
        ("Kit", Table(4)),
        ("Lou", Table(6)),
        ("Mo", Table(10)),
        ("Ned", Table(2)),
    ];
    assert_eq!(
        seating_report(&seats),
        [
            "Table 1: Eve",
            "Table 2: Ben, Fern, Ned",
            "Table 3: Ivy",
            "Table 4: Kit",
            "Table 5: Asha, Cal, Hal",
            "Table 6: Lou",
            "Table 7: Gus",
            "Table 8: Jo",
            "Table 9: Dee",
            "Table 10: Mo",
        ]
    );
}

#[test]
fn the_report_comes_out_the_same_every_time() {
    let seats = [
        ("Asha", Table(4)),
        ("Ben", Table(9)),
        ("Cal", Table(1)),
        ("Dee", Table(12)),
        ("Eve", Table(6)),
        ("Fern", Table(3)),
        ("Gus", Table(10)),
        ("Hal", Table(7)),
        ("Ivy", Table(2)),
        ("Jo", Table(11)),
        ("Kit", Table(5)),
        ("Lou", Table(8)),
    ];
    let first = seating_report(&seats);
    for _ in 0..5 {
        assert_eq!(seating_report(&seats), first);
    }
}

#[test]
fn nobody_seated_gives_an_empty_report() {
    assert!(seating_report(&[]).is_empty());
}
