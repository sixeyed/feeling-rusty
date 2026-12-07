//! A spam filter for a small mail server.
//!
//! - [`message`] has the [`Message`] type: a sender, a subject and a body.
//! - [`rules`] has the rules the filter knows, and how each one checks a
//!   message.
//! - [`filter`] has the [`Filter`]: a list of rules, and the answers it gives.
//!
//! The types the rest of the server uses are re-exported here, so callers
//! write `use l5_spam_filter::{BuiltIn, Filter, Message};`.

pub mod filter;
pub mod message;
pub mod rules;

pub use filter::Filter;
pub use message::Message;
pub use rules::{sender_rule, BodyPhrase, BuiltIn, Rule};
