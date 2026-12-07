//! A station's ticket barrier: a slot that takes a ticket, a gate that opens
//! for one passenger and closes behind them, and a log of what happened.

use std::mem;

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
        self.log.push(format!("ticket {} in", ticket.number));
        self.ticket.replace(ticket)
    }

    /// Hands back the ticket in the slot, if there is one, and logs it.
    pub fn return_ticket(&mut self) -> Option<Ticket> {
        let ticket = self.ticket.take()?;
        self.log.push(format!("ticket {} out", ticket.number));
        Some(ticket)
    }

    /// Puts a new message on the screen and hands back the old one.
    pub fn show(&mut self, message: &str) -> String {
        mem::replace(&mut self.message, message.to_string())
    }

    /// Hands over the log, leaving the barrier an empty one.
    pub fn collect_log(&mut self) -> Vec<String> {
        mem::take(&mut self.log)
    }

    /// Gives this barrier `other`'s log, and `other` this one's.
    pub fn swap_logs(&mut self, other: &mut Barrier) {
        mem::swap(&mut self.log, &mut other.log);
    }

    /// Opens the barrier for one passenger. It closes when the `Passage`
    /// is dropped, and nothing else can use the barrier until then.
    pub fn open(&mut self) -> Passage<'_> {
        self.log.push(String::from("open"));
        Passage { barrier: self }
    }
}

impl Default for Barrier {
    fn default() -> Self {
        Barrier::new()
    }
}

/// A barrier that's open for a passenger. Dropping it closes the barrier.
pub struct Passage<'a> {
    barrier: &'a mut Barrier,
}

impl Passage<'_> {
    /// Holds the barrier open for bags or a pushchair until the `Hold` is
    /// dropped.
    pub fn hold(&mut self) -> Hold<'_> {
        self.barrier.log.push(String::from("held"));
        Hold {
            barrier: self.barrier,
        }
    }
}

impl Drop for Passage<'_> {
    fn drop(&mut self) {
        self.barrier.log.push(String::from("closed"));
    }
}

/// A barrier held open. Dropping it releases the barrier.
pub struct Hold<'a> {
    barrier: &'a mut Barrier,
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        self.barrier.log.push(String::from("released"));
    }
}

/// A barrier whose state is part of its type: a `Barrier<Closed>` can only
/// be opened, and a `Barrier<Open>` can only be closed.
pub mod gate {
    use std::marker::PhantomData;

    use crate::Ticket;

    /// The states a barrier can be in, and what its sign says in each.
    pub trait BarrierState {
        /// The sign above the barrier.
        fn sign() -> &'static str;
    }

    /// A closed barrier. There are no values of this type: it's only ever
    /// used as a type.
    pub enum Closed {}

    /// An open barrier. Like `Closed`, it has no values.
    pub enum Open {}

    impl BarrierState for Closed {
        fn sign() -> &'static str {
            "Insert ticket"
        }
    }

    impl BarrierState for Open {
        fn sign() -> &'static str {
            "Walk through"
        }
    }

    /// A barrier in the state `State`. The state takes no space: only the
    /// log is stored.
    pub struct Barrier<State: BarrierState> {
        log: Vec<String>,
        state: PhantomData<State>,
    }

    impl Barrier<Closed> {
        /// A closed barrier with an empty log.
        pub fn new() -> Barrier<Closed> {
            Barrier {
                log: Vec::new(),
                state: PhantomData,
            }
        }

        /// Opens the barrier for a ticket.
        ///
        /// Only a closed barrier can be opened, so opening one twice
        /// doesn't compile:
        ///
        /// ```compile_fail,E0599
        /// use l5_ticket_barrier::gate::Barrier;
        /// use l5_ticket_barrier::Ticket;
        ///
        /// let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
        /// let open = Barrier::new().open(&ticket);
        /// open.open(&ticket);
        /// ```
        pub fn open(self, ticket: &Ticket) -> Barrier<Open> {
            let mut log = self.log;
            log.push(format!("open for {}", ticket.number));
            Barrier {
                log,
                state: PhantomData,
            }
        }
    }

    impl Default for Barrier<Closed> {
        fn default() -> Self {
            Barrier::new()
        }
    }

    impl Barrier<Open> {
        /// Closes the barrier behind the passenger.
        pub fn close(self) -> Barrier<Closed> {
            let mut log = self.log;
            log.push(String::from("closed"));
            Barrier {
                log,
                state: PhantomData,
            }
        }
    }

    impl<State: BarrierState> Barrier<State> {
        /// What the barrier has done, oldest first.
        pub fn log(&self) -> &[String] {
            &self.log
        }

        /// The sign for the barrier's state.
        pub fn sign(&self) -> &'static str {
            State::sign()
        }
    }
}
