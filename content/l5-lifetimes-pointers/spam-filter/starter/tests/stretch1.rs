use l5_spam_filter::{BodyPhrase, BuiltIn, Filter, Message, Rule};

/// A rule this crate has never seen: a subject written in capitals.
struct Shouting;

impl Rule for Shouting {
    fn flags(&self, message: &Message) -> bool {
        let letters: Vec<char> = message
            .subject
            .chars()
            .filter(|c| c.is_alphabetic())
            .collect();
        letters.len() >= 4 && letters.iter().all(|c| c.is_uppercase())
    }

    fn describe(&self) -> String {
        String::from("shouting subject")
    }
}

#[test]
fn a_body_phrase_is_found_in_any_case() {
    let rule = BodyPhrase::new("act now");
    let urgent = Message::new("deals@shop.example", "Hello", "Prices go up soon: ACT NOW");
    let calm = Message::new("sam@friends.example", "Hello", "No rush, act when you like");
    assert!(rule.flags(&urgent));
    assert!(!rule.flags(&calm));
    assert_eq!(rule.describe(), "body contains \"act now\"");
}

#[test]
fn the_built_in_rules_are_rules_too() {
    let rule = BuiltIn::TooManyLinks(2);
    let message = Message::new(
        "deals@shop.example",
        "Links",
        "https://a.example https://b.example https://c.example",
    );
    assert!(rule.flags(&message));
    assert_eq!(rule.describe(), "more than 2 links in the body");
}

#[test]
fn a_rule_the_crate_has_never_seen_can_join_a_filter() {
    let mut filter = Filter::new();
    filter.add_rule(Box::new(Shouting));
    let loud = Message::new("deals@shop.example", "FREE SHOES!!!", "Today only");
    let quiet = Message::new("sam@friends.example", "Free on Saturday?", "For lunch");
    assert!(filter.is_spam(&loud));
    assert!(!filter.is_spam(&quiet));
    assert_eq!(filter.reasons(&loud), ["shouting subject"]);
}

#[test]
fn one_filter_holds_built_in_and_new_rules_together() {
    let mut filter = Filter::new();
    filter.add(BuiltIn::SubjectKeyword(String::from("free")));
    filter.add_rule(Box::new(BodyPhrase::new("act now")));
    filter.add_rule(Box::new(Shouting));
    filter.add(BuiltIn::BlockedSender(String::from("deals@shop.example")));
    let message = Message::new("deals@shop.example", "FREE SHOES", "Act now!");
    assert_eq!(
        filter.reasons(&message),
        [
            "from blocked sender deals@shop.example",
            "subject contains \"free\"",
            "body contains \"act now\"",
            "shouting subject",
        ]
    );
}

#[test]
fn rules_of_different_types_fit_in_one_vec_of_boxes() {
    let rules: Vec<Box<dyn Rule>> = vec![
        Box::new(BuiltIn::SubjectKeyword(String::from("prize"))),
        Box::new(BodyPhrase::new("claim it")),
        Box::new(Shouting),
    ];
    let mut filter = Filter::new();
    for rule in rules {
        filter.add_rule(rule);
    }
    let message = Message::new("x@prizes.example", "YOUR PRIZE", "Claim it today");
    assert_eq!(filter.reasons(&message).len(), 3);
}

#[test]
fn a_body_phrase_keeps_its_own_copy_of_the_phrase() {
    let mut filter = Filter::new();
    let typed = String::from("act now");
    filter.add_rule(Box::new(BodyPhrase::new(&typed)));
    drop(typed);
    let message = Message::new("deals@shop.example", "Hello", "Act now");
    assert!(filter.is_spam(&message));
}
