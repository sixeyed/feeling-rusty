use l5_band_practice::{Band, Member, SetList};
use std::rc::Rc;

fn the_band() -> Band {
    Band::new(SetList::new(&[
        "Tin Roof Rain",
        "Slow Ferry",
        "Copper Wire",
    ]))
}

/// Asks what comes next through a shared reference, as anyone lent a member can.
fn ask(member: &Member, current: &str) -> Option<String> {
    member.whats_next(current)
}

#[test]
fn whats_next_is_the_song_after_the_current_one() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    assert_eq!(
        ana.whats_next("Tin Roof Rain"),
        Some(String::from("Slow Ferry"))
    );
    assert_eq!(
        ana.whats_next("Slow Ferry"),
        Some(String::from("Copper Wire"))
    );
}

#[test]
fn nothing_comes_after_the_last_song_or_a_song_not_on_the_list() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    assert_eq!(ana.whats_next("Copper Wire"), None);
    assert_eq!(ana.whats_next("Last Bus Home"), None);
}

#[test]
fn a_new_member_has_not_looked_yet() {
    let band = the_band();
    let ben = band.join("Ben", "bass");
    assert_eq!(ben.looks(), 0);
}

#[test]
fn every_question_counts_as_a_look_even_with_no_answer() {
    let band = the_band();
    let ben = band.join("Ben", "bass");
    ask(&ben, "Tin Roof Rain");
    ask(&ben, "Copper Wire");
    ask(&ben, "Last Bus Home");
    assert_eq!(ben.looks(), 3);
}

#[test]
fn looks_through_two_handles_count_on_the_same_member() {
    let band = the_band();
    let ben = Rc::new(band.join("Ben", "bass"));
    let on_the_rota = Rc::clone(&ben);
    on_the_rota.whats_next("Tin Roof Rain");
    ben.whats_next("Slow Ferry");
    assert_eq!(ben.looks(), 2);
    assert_eq!(on_the_rota.looks(), 2);
}

#[test]
fn each_member_counts_their_own_looks() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    ask(&ben, "Tin Roof Rain");
    ask(&ben, "Slow Ferry");
    ask(&ana, "Slow Ferry");
    assert_eq!(ben.looks(), 2);
    assert_eq!(ana.looks(), 1);
}
