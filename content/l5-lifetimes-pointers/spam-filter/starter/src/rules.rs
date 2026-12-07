//! The rules a filter can apply, and how each one checks a message.

use crate::message::Message;

/// The rules the filter is built with.
#[derive(Debug, Clone, PartialEq)]
pub enum BuiltIn {
    /// Flags every message from this address, in any case.
    BlockedSender(String),
    /// Flags a message whose subject contains this text, in any case.
    SubjectKeyword(String),
}

impl BuiltIn {
    /// True if this rule marks the message as spam.
    pub fn flags(&self, message: &Message) -> bool {
        match self {
            BuiltIn::BlockedSender(sender) => message.sender.eq_ignore_ascii_case(sender),
            BuiltIn::SubjectKeyword(keyword) => contains_ignoring_case(&message.subject, keyword),
        }
    }

    /// What the rule checks, as a reason shown to the user.
    pub fn describe(&self) -> String {
        match self {
            BuiltIn::BlockedSender(sender) => format!("from blocked sender {sender}"),
            BuiltIn::SubjectKeyword(keyword) => format!("subject contains \"{keyword}\""),
        }
    }
}

/// True if `text` contains `part`, ignoring case.
fn contains_ignoring_case(text: &str, part: &str) -> bool {
    text.to_lowercase().contains(&part.to_lowercase())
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
}
