use l2_waiting_list::stretch1::{admit, move_up, no_overtaking};

fn waits(list: &[(&str, u32)]) -> Vec<(String, u32)> {
    list.iter()
        .map(|(name, minutes)| (name.to_string(), *minutes))
        .collect()
}

#[test]
fn move_up_brings_long_waits_to_the_front_in_their_order() {
    let mut queue = waits(&[
        ("Asha", 10),
        ("Ben", 70),
        ("Chidi", 20),
        ("Dana", 90),
        ("Elif", 30),
    ]);
    assert_eq!(move_up(&mut queue, 60), 2);
    assert_eq!(
        queue,
        waits(&[
            ("Ben", 70),
            ("Dana", 90),
            ("Asha", 10),
            ("Chidi", 20),
            ("Elif", 30),
        ])
    );
}

#[test]
fn move_up_copes_with_neighbours_who_both_move() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 70), ("Chidi", 80), ("Dana", 65)]);
    assert_eq!(move_up(&mut queue, 60), 3);
    assert_eq!(
        queue,
        waits(&[("Ben", 70), ("Chidi", 80), ("Dana", 65), ("Asha", 10)])
    );
}

#[test]
fn move_up_leaves_the_list_alone_when_nobody_is_over_the_limit() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 60)]);
    assert_eq!(move_up(&mut queue, 60), 0);
    assert_eq!(queue, waits(&[("Asha", 10), ("Ben", 60)]));
}

#[test]
fn admit_adds_arrivals_ten_minutes_apart_at_the_back() {
    let mut queue = waits(&[("Asha", 5), ("Ben", 25)]);
    admit(&mut queue, vec!["Chidi".to_string(), "Dana".to_string()]);
    assert_eq!(
        queue,
        waits(&[("Asha", 5), ("Ben", 25), ("Chidi", 35), ("Dana", 45)])
    );
}

#[test]
fn admit_reports_who_is_next_and_the_new_length() {
    let mut queue = waits(&[("Asha", 5), ("Ben", 25)]);
    let arrivals = vec!["Chidi".to_string(), "Dana".to_string(), "Elif".to_string()];
    assert_eq!(admit(&mut queue, arrivals), "Asha is next of 5");
    assert_eq!(admit(&mut queue, Vec::new()), "Asha is next of 5");
}

#[test]
fn no_overtaking_raises_shorter_waits_behind_the_index() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 40), ("Chidi", 20), ("Dana", 55)]);
    assert_eq!(no_overtaking(&mut queue, 1), 1);
    assert_eq!(
        queue,
        waits(&[("Asha", 10), ("Ben", 40), ("Chidi", 40), ("Dana", 55)])
    );
}

#[test]
fn no_overtaking_counts_every_wait_it_raises() {
    let mut queue = waits(&[("Asha", 30), ("Ben", 5), ("Chidi", 30), ("Dana", 15)]);
    assert_eq!(no_overtaking(&mut queue, 0), 2);
    assert_eq!(
        queue,
        waits(&[("Asha", 30), ("Ben", 30), ("Chidi", 30), ("Dana", 30)])
    );
    assert_eq!(no_overtaking(&mut queue, 3), 0);
}
