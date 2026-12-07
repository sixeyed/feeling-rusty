//! The filter: a list of rules, and the answers it gives.

use crate::message::Message;
use crate::rules::{BuiltIn, FnRule, Rule};

/// Decides whether a message is spam by asking each of its rules in turn.
#[derive(Default)]
pub struct Filter {
    rules: Vec<Box<dyn Rule>>,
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
            BuiltIn::SubjectKeyword(_) | BuiltIn::TooManyLinks(_) => false,
        };
        if goes_first {
            self.rules.insert(0, Box::new(rule));
        } else {
            self.rules.push(Box::new(rule));
        }
    }

    /// Adds a rule of any type, checked after the rules already added.
    pub fn add_rule(&mut self, rule: Box<dyn Rule>) {
        self.rules.push(rule);
    }

    /// Adds a closure as a rule, with the reason to give when it flags a
    /// message.
    pub fn add_fn(&mut self, description: &str, check: Box<dyn Fn(&Message) -> bool>) {
        self.add_rule(Box::new(FnRule::new(description, check)));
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

    /// For each rule, in the order they are checked, its description and
    /// how many of `messages` it flags.
    pub fn tally(&self, messages: &[Message]) -> Vec<(String, usize)> {
        self.rules
            .iter()
            .map(|rule| {
                let flagged = messages
                    .iter()
                    .filter(|message| rule.flags(message))
                    .count();
                (rule.describe(), flagged)
            })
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
