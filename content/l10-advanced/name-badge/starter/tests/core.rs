use l10_name_badge::Badge;

#[derive(Badge)]
struct Speaker;

#[derive(Badge)]
struct Volunteer;

#[derive(Badge)]
struct KeynoteSpeaker;

#[derive(Badge)]
struct PressPassHolder;

#[derive(Badge)]
struct Track2Host;

#[derive(Badge)]
struct Crew {}

#[derive(Badge)]
#[allow(dead_code)]
struct Organiser {
    name: String,
}

#[test]
fn a_one_word_name_is_its_own_title() {
    assert_eq!(Speaker::TITLE, "SPEAKER");
    assert_eq!(Volunteer::TITLE, "VOLUNTEER");
}

#[test]
fn each_capital_after_the_first_starts_a_new_word() {
    assert_eq!(KeynoteSpeaker::TITLE, "KEYNOTE SPEAKER");
    assert_eq!(PressPassHolder::TITLE, "PRESS PASS HOLDER");
    assert_eq!(Track2Host::TITLE, "TRACK2 HOST");
}

#[test]
fn the_title_is_a_constant() {
    const HEADING: &str = KeynoteSpeaker::TITLE;
    const WIDTH: usize = PressPassHolder::TITLE.len();
    assert_eq!(HEADING, "KEYNOTE SPEAKER");
    assert_eq!(WIDTH, 17);
}

#[test]
fn a_struct_with_fields_is_titled_by_its_name() {
    assert_eq!(Organiser::TITLE, "ORGANISER");
    assert_eq!(Crew::TITLE, "CREW");
}

#[test]
fn a_badge_with_nothing_on_it_is_just_the_title() {
    assert_eq!(Speaker.badge(), "SPEAKER");
    assert_eq!(KeynoteSpeaker.badge(), "KEYNOTE SPEAKER");
    assert_eq!(Crew {}.badge(), "CREW");
}
