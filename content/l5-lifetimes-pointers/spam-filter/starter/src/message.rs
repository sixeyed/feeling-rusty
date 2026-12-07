//! The messages the filter reads.

/// One incoming message.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    /// The sender's address, such as `deals@shop.example`.
    pub sender: String,
    pub subject: String,
    pub body: String,
}

impl Message {
    /// Makes a message from its three parts.
    pub fn new(sender: &str, subject: &str, body: &str) -> Message {
        Message {
            sender: sender.to_string(),
            subject: subject.to_string(),
            body: body.to_string(),
        }
    }
}
