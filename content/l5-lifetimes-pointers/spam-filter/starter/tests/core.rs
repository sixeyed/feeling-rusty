use l5_spam_filter::{BuiltIn, Filter, Message};

fn filter_with(rule: BuiltIn) -> Filter {
    let mut filter = Filter::new();
    filter.add(rule);
    filter
}

#[test]
fn a_body_with_more_links_than_the_limit_is_spam() {
    let filter = filter_with(BuiltIn::TooManyLinks(2));
    let message = Message::new(
        "deals@shop.example",
        "Today only",
        "Shoes at https://shop.example/shoes, hats at https://shop.example/hats\nand coats at http://shop.example/coats",
    );
    assert!(filter.is_spam(&message));
}

#[test]
fn a_body_with_exactly_the_limit_is_not_spam() {
    let filter = filter_with(BuiltIn::TooManyLinks(2));
    let message = Message::new(
        "sam@friends.example",
        "Photos",
        "Day one: https://photos.example/1 and day two: https://photos.example/2",
    );
    assert!(!filter.is_spam(&message));
}

#[test]
fn only_words_that_start_with_http_or_https_are_links() {
    let message = Message::new(
        "sam@friends.example",
        "Where to look",
        "http://one.example www.two.example ftp://three.example https://four.example see:https://five.example http",
    );
    assert!(filter_with(BuiltIn::TooManyLinks(1)).is_spam(&message));
    assert!(!filter_with(BuiltIn::TooManyLinks(2)).is_spam(&message));
}

#[test]
fn the_link_rule_gives_its_reason() {
    let filter = filter_with(BuiltIn::TooManyLinks(2));
    let message = Message::new(
        "deals@shop.example",
        "Today only",
        "https://shop.example/a https://shop.example/b https://shop.example/c",
    );
    assert_eq!(filter.reasons(&message), ["more than 2 links in the body"]);
}

#[test]
fn a_link_rule_is_checked_after_sender_rules_and_in_the_order_added() {
    let mut filter = Filter::new();
    filter.add(BuiltIn::TooManyLinks(0));
    filter.add(BuiltIn::SubjectKeyword(String::from("offer")));
    filter.add(BuiltIn::BlockedSender(String::from("deals@shop.example")));
    let message = Message::new(
        "deals@shop.example",
        "A special offer",
        "See https://shop.example",
    );
    assert_eq!(
        filter.reasons(&message),
        [
            "from blocked sender deals@shop.example",
            "more than 0 links in the body",
            "subject contains \"offer\"",
        ]
    );
}

#[test]
fn the_older_rules_work_as_before() {
    let mut filter = Filter::new();
    filter.add(BuiltIn::BlockedSender(String::from("deals@shop.example")));
    filter.add(BuiltIn::SubjectKeyword(String::from("prize")));
    filter.add(BuiltIn::TooManyLinks(3));
    let clean = Message::new("sam@friends.example", "Lunch?", "One o'clock at the cafe");
    assert!(!filter.is_spam(&clean));
    assert!(filter.reasons(&clean).is_empty());
    let prize = Message::new("sam@friends.example", "You won a PRIZE", "Really");
    assert_eq!(filter.reasons(&prize), ["subject contains \"prize\""]);
}
