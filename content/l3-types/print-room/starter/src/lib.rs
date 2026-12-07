//! An office print room: jobs queue up for the printer and come out in turn.
//!
//! A job is a document name and a page count. Each page uses one sheet of paper.

use std::collections::VecDeque;

/// One document sent to the printer.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub document: String,
    pub pages: u32,
}

impl Job {
    /// A job to print `pages` pages of `document`.
    pub fn new(document: &str, pages: u32) -> Job {
        todo!("build a Job for {pages} pages of {document}")
    }
}

/// The everyday queue: first in, first out.
///
/// Add your own field: a `VecDeque<Job>`. `Default` is derived so that
/// `PrintQueue::default()` gives you an empty queue once the field exists.
#[derive(Debug, Default)]
pub struct PrintQueue {}

impl PrintQueue {
    /// An empty queue.
    pub fn new() -> Self {
        todo!("start with no jobs")
    }

    /// Adds a job to the back of the queue.
    pub fn submit(&mut self, job: Job) {
        todo!("add {job:?} at the back")
    }

    /// Takes the job at the front of the queue, if there is one.
    pub fn next_job(&mut self) -> Option<Job> {
        todo!("take the job at the front")
    }

    /// Puts a job that jammed back at the front, so it prints next.
    pub fn jammed(&mut self, job: Job) {
        todo!("put {job:?} back at the front")
    }

    /// The jobs still waiting, front first.
    pub fn waiting(&self) -> &VecDeque<Job> {
        todo!("lend out the queue")
    }

    /// The total number of pages still waiting to print.
    pub fn pages_waiting(&self) -> u32 {
        todo!("add up the pages of every waiting job")
    }
}
