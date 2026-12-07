//! The filter: a list of rules, and the answers it gives.

use crate::message::Message;
use crate::rules::BuiltIn;

/// Decides whether a message is spam by asking each of its rules in turn.
#[derive(Default)]
pub struct Filter {
    rules: Vec<BuiltIn>,
}

impl Filter {
    /// Makes a filter with no rules, which lets everything through.
    pub fn new() -> Filter {
        Filter::default()
    }

    /// Adds a rule. Sender rules go to the front: they are the quickest to
    /// check, and `is_spam` stops at the first rule that flags a message.
    /// Other rules are checked in the order they were added.
    pub fn add(&mut self, rule: BuiltIn) {
        let goes_first = match rule {
            BuiltIn::BlockedSender(_) => true,
            BuiltIn::SubjectKeyword(_) => false,
        };
        if goes_first {
            self.rules.insert(0, rule);
        } else {
            self.rules.push(rule);
        }
    }

    /// True if any rule flags the message.
    pub fn is_spam(&self, message: &Message) -> bool {
        self.rules.iter().any(|rule| rule.flags(message))
    }

    /// Why the message is spam: the description of every rule that flags
    /// it, in the order the rules are checked. Empty if it isn't spam.
    pub fn reasons(&self, message: &Message) -> Vec<String> {
        self.rules
            .iter()
            .filter(|rule| rule.flags(message))
            .map(|rule| rule.describe())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sender_rules_are_checked_first() {
        let mut filter = Filter::new();
        filter.add(BuiltIn::SubjectKeyword(String::from("offer")));
        filter.add(BuiltIn::BlockedSender(String::from("deals@shop.example")));
        let message = Message::new("deals@shop.example", "An offer", "Hi");
        assert_eq!(
            filter.reasons(&message),
            [
                "from blocked sender deals@shop.example",
                "subject contains \"offer\""
            ]
        );
    }

    #[test]
    fn an_empty_filter_lets_everything_through() {
        let message = Message::new("deals@shop.example", "An offer", "Hi");
        assert!(!Filter::new().is_spam(&message));
    }
}
