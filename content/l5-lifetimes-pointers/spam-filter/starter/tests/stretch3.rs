use l5_spam_filter::{sender_rule, BuiltIn, Filter, Message};

/// A message from `sender`; only the sender matters to a sender rule.
fn from(sender: &str) -> Message {
    Message::new(sender, "Hi", "Hi")
}

#[test]
fn a_closure_can_be_a_rule() {
    let mut filter = Filter::new();
    filter.add_fn("no subject", Box::new(|message| message.subject.is_empty()));
    let blank = Message::new("deals@shop.example", "", "Open me");
    let titled = Message::new("sam@friends.example", "Lunch?", "One o'clock");
    assert!(filter.is_spam(&blank));
    assert!(!filter.is_spam(&titled));
    assert_eq!(filter.reasons(&blank), ["no subject"]);
}

#[test]
fn different_closures_and_rules_share_one_filter() {
    let longest = 40;
    let mut filter = Filter::new();
    filter.add_fn("no subject", Box::new(|message| message.subject.is_empty()));
    filter.add(BuiltIn::SubjectKeyword(String::from("prize")));
    filter.add_fn(
        "long body",
        Box::new(move |message| message.body.len() > longest),
    );
    let message = Message::new(
        "x@prizes.example",
        "",
        "Claim your prize today, before somebody else does",
    );
    assert_eq!(filter.reasons(&message), ["no subject", "long body"]);
    let prize = Message::new("x@prizes.example", "A prize", "Yours");
    assert_eq!(filter.reasons(&prize), ["subject contains \"prize\""]);
}

#[test]
fn a_sender_rule_with_an_at_sign_blocks_the_whole_domain() {
    let rule = sender_rule("@bargains.example");
    assert!(rule(&from("deals@bargains.example")));
    assert!(rule(&from("Sales@Bargains.Example")));
    assert!(!rule(&from("deals@notbargains.example")));
    assert!(!rule(&from("bargains.example@mail.example")));
}

#[test]
fn a_sender_rule_without_an_at_sign_blocks_one_address() {
    let rule = sender_rule("deals@shop.example");
    assert!(rule(&from("deals@shop.example")));
    assert!(rule(&from("DEALS@shop.example")));
    assert!(!rule(&from("sam@shop.example")));
    assert!(!rule(&from("olddeals@shop.example")));
}

#[test]
fn both_kinds_of_sender_rule_have_the_same_type() {
    let typed = String::from("@bargains.example");
    let domain: Box<dyn Fn(&Message) -> bool> = sender_rule(&typed);
    drop(typed);
    let address = sender_rule("sam@friends.example");
    let rules = [domain, address];
    let message = from("sam@friends.example");
    assert!(!rules[0](&message));
    assert!(rules[1](&message));
}

#[test]
fn a_sender_rule_goes_in_a_filter_like_any_closure() {
    let mut filter = Filter::new();
    filter.add_fn("from bargains.example", sender_rule("@bargains.example"));
    filter.add_fn("from sam", sender_rule("sam@friends.example"));
    let message = from("deals@bargains.example");
    assert_eq!(filter.reasons(&message), ["from bargains.example"]);
    assert_eq!(
        filter.tally(&[message]),
        [
            (String::from("from bargains.example"), 1),
            (String::from("from sam"), 0),
        ]
    );
}
