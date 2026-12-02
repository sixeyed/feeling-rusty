use l2_waiting_list::stretch3::{longest_wait, slot_in, wait_band};

fn waits(list: &[(&str, u32)]) -> Vec<(String, u32)> {
    list.iter()
        .map(|(name, minutes)| (name.to_string(), *minutes))
        .collect()
}

#[test]
fn slot_in_goes_in_front_of_the_first_longer_wait() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 30), ("Chidi", 50)]);
    assert_eq!(slot_in(&mut queue, "Dana", 20), 1);
    assert_eq!(
        queue,
        waits(&[("Asha", 10), ("Dana", 20), ("Ben", 30), ("Chidi", 50)])
    );
    assert_eq!(slot_in(&mut queue, "Elif", 5), 0);
    assert_eq!(queue[0], ("Elif".to_string(), 5));
}

#[test]
fn slot_in_goes_to_the_back_when_nobody_waits_longer() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 30)]);
    assert_eq!(slot_in(&mut queue, "Chidi", 45), 2);
    assert_eq!(queue, waits(&[("Asha", 10), ("Ben", 30), ("Chidi", 45)]));
}

#[test]
fn slot_in_goes_behind_someone_with_the_same_wait() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 30)]);
    assert_eq!(slot_in(&mut queue, "Chidi", 30), 2);
    assert_eq!(slot_in(&mut queue, "Dana", 10), 1);
}

#[test]
fn slot_in_works_on_an_empty_list() {
    let mut queue = waits(&[]);
    assert_eq!(slot_in(&mut queue, "Asha", 10), 0);
    assert_eq!(queue, waits(&[("Asha", 10)]));
}

#[test]
fn wait_band_names_all_three_bands() {
    let queue = waits(&[("Asha", 0), ("Ben", 14), ("Chidi", 15), ("Dana", 44)]);
    assert_eq!(wait_band(&queue, 0), "Asha: short wait");
    assert_eq!(wait_band(&queue, 1), "Ben: short wait");
    assert_eq!(wait_band(&queue, 2), "Chidi: medium wait");
    assert_eq!(wait_band(&queue, 3), "Dana: medium wait");
    let queue = waits(&[("Elif", 45), ("Femi", 240)]);
    assert_eq!(wait_band(&queue, 0), "Elif: long wait");
    assert_eq!(wait_band(&queue, 1), "Femi: long wait");
}

#[test]
fn longest_wait_names_the_longest_and_the_first_of_equals() {
    let queue = waits(&[("Asha", 10), ("Noor", 50), ("Ben", 30), ("Chidi", 50)]);
    assert_eq!(
        longest_wait(&queue),
        "Noor has the longest wait: 50 minutes"
    );
    let queue = waits(&[("Asha", 10)]);
    assert_eq!(
        longest_wait(&queue),
        "Asha has the longest wait: 10 minutes"
    );
}
