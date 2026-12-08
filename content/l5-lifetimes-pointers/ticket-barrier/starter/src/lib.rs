//! A station's ticket barrier: a slot that takes a ticket, a screen, and a
//! log of what the barrier has done.

/// A ticket. There's only ever one of each, so a `Ticket` can't be cloned.
#[derive(Debug, PartialEq)]
pub struct Ticket {
    pub number: u32,
    pub journey: String,
}

impl Ticket {
    /// Makes a ticket for a journey.
    pub fn new(number: u32, journey: &str) -> Ticket {
        Ticket {
            number,
            journey: journey.to_string(),
        }
    }
}

/// A barrier with a ticket slot, a screen, and a log of what it has done
/// since the log was last collected.
#[derive(Debug)]
pub struct Barrier {
    ticket: Option<Ticket>,
    message: String,
    log: Vec<String>,
}

impl Barrier {
    /// A barrier with an empty slot, "Insert ticket" on its screen, and an
    /// empty log.
    pub fn new() -> Barrier {
        Barrier {
            ticket: None,
            message: String::from("Insert ticket"),
            log: Vec::new(),
        }
    }

    /// The ticket in the slot, if there is one.
    pub fn ticket(&self) -> Option<&Ticket> {
        self.ticket.as_ref()
    }

    /// What the screen says.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// What the barrier has done since its log was last collected, oldest
    /// first.
    pub fn log(&self) -> &[String] {
        &self.log
    }

    /// Puts a ticket in the slot and logs it. A ticket already in the slot
    /// comes back out.
    pub fn insert(&mut self, ticket: Ticket) -> Option<Ticket> {
        todo!("put ticket {} in the slot", ticket.number)
    }

    /// Hands back the ticket in the slot, if there is one, and logs it.
    pub fn return_ticket(&mut self) -> Option<Ticket> {
        todo!("take the ticket out of the slot")
    }

    /// Puts a new message on the screen and hands back the old one.
    pub fn show(&mut self, message: &str) -> String {
        todo!("put {message:?} on the screen")
    }

    /// Hands over the log, leaving the barrier an empty one.
    pub fn collect_log(&mut self) -> Vec<String> {
        todo!("hand over the log")
    }

    /// Gives this barrier `other`'s log, and `other` this one's.
    pub fn swap_logs(&mut self, other: &mut Barrier) {
        todo!("swap logs with {other:?}")
    }
}

impl Default for Barrier {
    fn default() -> Self {
        Barrier::new()
    }
}
