use l10_name_badge::Badge;

#[derive(Badge)]
struct Speaker<'a> {
    name: &'a str,
    #[badge(label = "Talk")]
    talk: &'a str,
    // A Vec isn't Display, so this only builds if the field is left out.
    #[badge(skip)]
    slides: Vec<String>,
}

#[derive(Badge)]
struct Attendee {
    #[badge(label = "Name")]
    name: String,
    #[badge(label = "Dietary needs (if any)")]
    diet: String,
    #[badge(skip)]
    email: String,
}

#[derive(Badge)]
struct Volunteer {
    /// The volunteer's first name, as they'd like it printed.
    name: String,
    #[allow(dead_code)]
    shift: String,
}

#[derive(Badge)]
struct Guest {
    #[badge(skip)]
    name: String,
    #[badge(skip)]
    host: String,
}

fn speaker(slides: &[&str]) -> Speaker<'static> {
    Speaker {
        name: "Ada Okafor",
        talk: "Borrowing without tears",
        slides: slides.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn a_skipped_field_is_left_off_the_badge() {
    assert_eq!(
        speaker(&["intro", "the borrow checker"]).badge(),
        "SPEAKER\nname: Ada Okafor\nTalk: Borrowing without tears"
    );
    assert_eq!(speaker(&[]).slides.len(), 0);
}

#[test]
fn a_label_takes_the_place_of_the_field_name() {
    let attendee = Attendee {
        name: "Sam Reyes".to_string(),
        diet: "none".to_string(),
        email: "sam@example.com".to_string(),
    };
    assert_eq!(
        attendee.badge(),
        "ATTENDEE\nName: Sam Reyes\nDietary needs (if any): none"
    );
    assert!(!attendee.badge().contains(&attendee.email));
}

#[test]
fn doc_comments_and_other_attributes_change_nothing() {
    let volunteer = Volunteer {
        name: "Jo".to_string(),
        shift: "morning".to_string(),
    };
    assert_eq!(volunteer.badge(), "VOLUNTEER\nname: Jo\nshift: morning");
}

#[test]
fn a_badge_with_every_field_skipped_is_just_the_title() {
    let guest = Guest {
        name: "Mei Lin".to_string(),
        host: "Crab Tools".to_string(),
    };
    assert_eq!(guest.badge(), "GUEST");
    assert_eq!(guest.name.len() + guest.host.len(), 17);
}
