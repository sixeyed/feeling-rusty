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

fn inbox() -> Vec<Message> {
    vec![
        Message::new("deals@shop.example", "WIN A PRIZE", "Act now"),
        Message::new("sam@friends.example", "Lunch?", "One o'clock"),
        Message::new(
            "x@prizes.example",
            "Your prize is waiting",
            "Act now to claim it",
        ),
        Message::new("deals@shop.example", "NEW SHOES", "In store today"),
    ]
}

#[test]
fn a_rule_counts_the_messages_it_flags() {
    let messages = inbox();
    assert_eq!(
        BuiltIn::SubjectKeyword(String::from("prize")).count_flagged(&messages),
        2
    );
    assert_eq!(BodyPhrase::new("act now").count_flagged(&messages), 2);
    assert_eq!(BuiltIn::TooManyLinks(0).count_flagged(&messages), 0);
}

#[test]
fn a_rule_can_count_any_collection_of_messages() {
    let messages = inbox();
    let rule = BuiltIn::BlockedSender(String::from("deals@shop.example"));
    assert_eq!(rule.count_flagged(messages.iter().take(2)), 1);
    assert_eq!(rule.count_flagged([&messages[3], &messages[0]]), 2);
    assert_eq!(rule.count_flagged(Vec::new()), 0);
}

#[test]
fn a_rule_the_crate_has_never_seen_can_count_too() {
    assert_eq!(Shouting.count_flagged(&inbox()), 2);
}

#[test]
fn the_filter_still_holds_rules_of_any_type() {
    let mut filter = Filter::new();
    filter.add(BuiltIn::SubjectKeyword(String::from("lunch")));
    filter.add_rule(Box::new(Shouting));
    let messages = inbox();
    assert!(filter.is_spam(&messages[0]));
    assert!(filter.is_spam(&messages[1]));
    assert!(!filter.is_spam(&messages[2]));
}

#[test]
fn a_tally_counts_what_each_rule_flags_in_the_order_they_are_checked() {
    let mut filter = Filter::new();
    filter.add(BuiltIn::SubjectKeyword(String::from("prize")));
    filter.add_rule(Box::new(Shouting));
    filter.add(BuiltIn::BlockedSender(String::from("deals@shop.example")));
    assert_eq!(
        filter.tally(&inbox()),
        [
            (String::from("from blocked sender deals@shop.example"), 2),
            (String::from("subject contains \"prize\""), 2),
            (String::from("shouting subject"), 2),
        ]
    );
}

#[test]
fn a_tally_of_no_messages_counts_nothing() {
    let mut filter = Filter::new();
    filter.add_rule(Box::new(BodyPhrase::new("act now")));
    assert_eq!(
        filter.tally(&[]),
        [(String::from("body contains \"act now\""), 0)]
    );
}
