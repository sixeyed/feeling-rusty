//! The rules a filter can apply, and how each one checks a message.

use crate::message::Message;

/// Anything that can look at a message and say whether it's spam.
pub trait Rule {
    /// True if this rule marks the message as spam.
    fn flags(&self, message: &Message) -> bool;

    /// What the rule checks, as a reason shown to the user.
    fn describe(&self) -> String;

    /// How many of `messages` this rule flags.
    fn count_flagged<'m>(&self, messages: impl IntoIterator<Item = &'m Message>) -> usize
    where
        Self: Sized,
    {
        messages
            .into_iter()
            .filter(|message| self.flags(message))
            .count()
    }
}

/// The rules the filter is built with.
#[derive(Debug, Clone, PartialEq)]
pub enum BuiltIn {
    /// Flags every message from this address, in any case.
    BlockedSender(String),
    /// Flags a message whose subject contains this text, in any case.
    SubjectKeyword(String),
    /// Flags a message whose body has more than this many links.
    TooManyLinks(usize),
}

impl Rule for BuiltIn {
    fn flags(&self, message: &Message) -> bool {
        match self {
            BuiltIn::BlockedSender(sender) => message.sender.eq_ignore_ascii_case(sender),
            BuiltIn::SubjectKeyword(keyword) => contains_ignoring_case(&message.subject, keyword),
            BuiltIn::TooManyLinks(limit) => count_links(&message.body) > *limit,
        }
    }

    fn describe(&self) -> String {
        match self {
            BuiltIn::BlockedSender(sender) => format!("from blocked sender {sender}"),
            BuiltIn::SubjectKeyword(keyword) => format!("subject contains \"{keyword}\""),
            BuiltIn::TooManyLinks(limit) => format!("more than {limit} links in the body"),
        }
    }
}

/// Flags a message whose body contains a phrase, in any case.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyPhrase {
    phrase: String,
}

impl BodyPhrase {
    /// Makes the rule, with its own copy of the phrase.
    pub fn new(phrase: &str) -> BodyPhrase {
        BodyPhrase {
            phrase: phrase.to_string(),
        }
    }
}

impl Rule for BodyPhrase {
    fn flags(&self, message: &Message) -> bool {
        contains_ignoring_case(&message.body, &self.phrase)
    }

    fn describe(&self) -> String {
        format!("body contains \"{}\"", self.phrase)
    }
}

/// A rule made from a closure, with a description to give as its reason.
pub struct FnRule {
    description: String,
    check: Box<dyn Fn(&Message) -> bool>,
}

impl FnRule {
    /// Makes the rule from a description and a boxed closure.
    pub fn new(description: &str, check: Box<dyn Fn(&Message) -> bool>) -> FnRule {
        FnRule {
            description: description.to_string(),
            check,
        }
    }
}

impl Rule for FnRule {
    fn flags(&self, message: &Message) -> bool {
        (self.check)(message)
    }

    fn describe(&self) -> String {
        self.description.clone()
    }
}

/// A check on the sender. A pattern that starts with `@` matches every
/// address at that domain; any other pattern matches one address. Both
/// ignore case.
pub fn sender_rule(pattern: &str) -> Box<dyn Fn(&Message) -> bool> {
    let pattern = pattern.to_lowercase();
    if pattern.starts_with('@') {
        Box::new(move |message| message.sender.to_lowercase().ends_with(&pattern))
    } else {
        Box::new(move |message| message.sender.eq_ignore_ascii_case(&pattern))
    }
}

/// True if `text` contains `part`, ignoring case.
fn contains_ignoring_case(text: &str, part: &str) -> bool {
    text.to_lowercase().contains(&part.to_lowercase())
}

/// How many words in `text` are links: words that start with `http://` or
/// `https://`.
fn count_links(text: &str) -> usize {
    text.split_whitespace()
        .filter(|word| word.starts_with("http://") || word.starts_with("https://"))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blocked_sender_is_matched_in_any_case() {
        let rule = BuiltIn::BlockedSender(String::from("deals@shop.example"));
        let message = Message::new("Deals@Shop.example", "Hello", "Hi");
        assert!(rule.flags(&message));
    }

    #[test]
    fn a_keyword_can_be_part_of_a_longer_word() {
        let rule = BuiltIn::SubjectKeyword(String::from("win"));
        let message = Message::new("a@b.example", "You are a WINNER", "Hi");
        assert!(rule.flags(&message));
    }

    #[test]
    fn a_link_is_a_word_that_starts_with_http_or_https() {
        assert_eq!(count_links("http://a.example www.b.example https://c"), 2);
    }
}
